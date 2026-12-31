#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

#include "include/cef_api_hash.h"
#include "include/capi/cef_app_capi.h"
#include "include/capi/cef_browser_capi.h"
#include "include/capi/cef_client_capi.h"
#include "include/capi/cef_context_menu_handler_capi.h"
#include "include/capi/cef_cookie_capi.h"
#include "include/capi/cef_display_handler_capi.h"
#include "include/capi/cef_download_handler_capi.h"
#include "include/capi/cef_find_handler_capi.h"
#include "include/capi/cef_keyboard_handler_capi.h"
#include "include/capi/cef_life_span_handler_capi.h"
#include "include/capi/cef_load_handler_capi.h"
#include "include/capi/cef_menu_model_capi.h"
#include "include/capi/cef_permission_handler_capi.h"
#include "include/capi/cef_request_capi.h"
#include "include/capi/cef_request_handler_capi.h"
#include "include/capi/cef_resource_handler_capi.h"
#include "include/capi/cef_resource_request_handler_capi.h"
#include "include/internal/cef_string.h"
#include "include/internal/cef_string_list.h"

// Event callback into Rust (may be called from UI or IO thread; Rust queues thread-safely):
// kind:
//   1 = created
//   2 = closed
//   3 = title
//   4 = address
//   5 = loading_state ("1,back,fwd" or "0,back,fwd")
//   7 = download_update ("name|status")
//   8 = media_or_nonget ("post" | "media_on" | "media_off")
//   9 = popup (url)
//  10 = ui_ipc (json body from shell POST https://vesper.internal/ipc)
//  11 = favicon (url)
//  12 = probe_result (console __VSP_<nonce>:<json>)
//  13 = find_result ("active|count")
typedef void (*VesperCefCallback)(uint64_t tab_id, int kind, const char* text);

// Policy callback into Rust (lock-free atomic checks, safe from IO thread):
// kind:
//   1 = browse (url) -> 0=allow, 1=cancel, 2=upgrade_https
//   2 = subresource (url) -> 0=allow, 1=block (AdBlock/Trackers)
//   3 = download (suggested_or_url) -> 0=allow, 1=block
//   4 = permission (bitmask string: "cam"|"mic"|"geo"|"notify") -> 0=default, 1=deny
//   5 = send_gpc ("") -> 0=no, 1=yes (Balanced/Strict)
typedef int (*VesperPolicyCallback)(uint64_t tab_id, int kind, const char* text);

// Keyboard shortcut callback into Rust:
// Returns 1 if handled as browser shortcut, 0 to pass to page.
typedef int (*VesperKeyCallback)(uint64_t tab_id, int vk, uint32_t modifiers);

static VesperCefCallback g_cb = NULL;
static VesperPolicyCallback g_policy = NULL;
static VesperKeyCallback g_key = NULL;

static const char* shell_script;
static size_t shell_script_len;
static char* g_shell_html = NULL;
static size_t g_shell_html_len = 0;
static char g_builtin_dir[MAX_PATH] = {0};
static char g_local_dir[MAX_PATH] = {0};

typedef struct TabSlot {
    uint64_t tab_id;
    cef_browser_t* browser;
    HWND hwnd;
    int alive;
    int is_shell;
} TabSlot;

#define MAX_SLOTS 128
static TabSlot g_slots[MAX_SLOTS];

static TabSlot* find_slot(uint64_t tab_id) {
    for (int i = 0; i < MAX_SLOTS; i++) {
        if (g_slots[i].alive && g_slots[i].tab_id == tab_id) return &g_slots[i];
    }
    return NULL;
}

static TabSlot* alloc_slot(uint64_t tab_id, int is_shell) {
    for (int i = 0; i < MAX_SLOTS; i++) {
        if (!g_slots[i].alive) {
            memset(&g_slots[i], 0, sizeof(TabSlot));
            g_slots[i].tab_id = tab_id;
            g_slots[i].alive = 1;
            g_slots[i].is_shell = is_shell;
            return &g_slots[i];
        }
    }
    return NULL;
}

static char* cef_str_to_utf8(const cef_string_t* s) {
    if (!s || !s->str || s->length == 0) {
        char* empty = (char*)malloc(1);
        if (empty) empty[0] = 0;
        return empty;
    }
    int need = WideCharToMultiByte(CP_UTF8, 0, (const wchar_t*)s->str, (int)s->length, NULL, 0, NULL, NULL);
    if (need <= 0) {
        char* empty = (char*)malloc(1);
        if (empty) empty[0] = 0;
        return empty;
    }
    char* buf = (char*)malloc((size_t)need + 1);
    if (!buf) return NULL;
    WideCharToMultiByte(CP_UTF8, 0, (const wchar_t*)s->str, (int)s->length, buf, need, NULL, NULL);
    buf[need] = 0;
    return buf;
}

static char* cef_userfree_to_utf8(cef_string_userfree_t s) {
    char* out = cef_str_to_utf8(s);
    if (s) cef_string_userfree_free(s);
    return out;
}

static void emit_utf16(uint64_t tab_id, int kind, const cef_string_t* s) {
    if (!g_cb) return;
    char* u = cef_str_to_utf8(s);
    if (u) {
        g_cb(tab_id, kind, u);
        free(u);
    }
}

static void utf8_to_cef(const char* src, cef_string_t* dst) {
    memset(dst, 0, sizeof(*dst));
    if (!src || !src[0]) return;
    cef_string_from_utf8(src, strlen(src), dst);
}

// ---------- Memory Resource Handler for https://vesper.internal/* ----------

typedef struct MemResource {
    cef_resource_handler_t handler;
    volatile LONG refs;
    unsigned char* data;
    size_t len;
    size_t offset;
    int status;
    char mime[64];
} MemResource;

static void CEF_CALLBACK mr_add_ref(cef_base_ref_counted_t* b) {
    InterlockedIncrement(&((MemResource*)b)->refs);
}
static int CEF_CALLBACK mr_release(cef_base_ref_counted_t* b) {
    MemResource* m = (MemResource*)b;
    if (InterlockedDecrement(&m->refs) == 0) {
        free(m->data);
        free(m);
        return 1;
    }
    return 0;
}
static int CEF_CALLBACK mr_one(cef_base_ref_counted_t* b) {
    return InterlockedCompareExchange(&((MemResource*)b)->refs, 0, 0) == 1;
}
static int CEF_CALLBACK mr_any(cef_base_ref_counted_t* b) {
    return InterlockedCompareExchange(&((MemResource*)b)->refs, 0, 0) > 0;
}

static int CEF_CALLBACK mr_open(
    cef_resource_handler_t* self,
    cef_request_t* request,
    int* handle_request,
    cef_callback_t* callback
) {
    (void)self;
    if (request) request->base.release(&request->base);
    if (callback) callback->base.release(&callback->base);
    *handle_request = 1;
    return 1;
}

static void CEF_CALLBACK mr_get_headers(
    cef_resource_handler_t* self,
    cef_response_t* response,
    int64_t* response_length,
    cef_string_t* redirectUrl
) {
    (void)redirectUrl;
    MemResource* m = (MemResource*)self;
    cef_string_t mime;
    utf8_to_cef(m->mime, &mime);
    response->set_mime_type(response, &mime);
    cef_string_clear(&mime);
    response->set_status(response, m->status);
    *response_length = (int64_t)m->len;
    response->base.release(&response->base);
}

static int CEF_CALLBACK mr_read(
    cef_resource_handler_t* self,
    void* data_out,
    int bytes_to_read,
    int* bytes_read,
    cef_resource_read_callback_t* callback
) {
    MemResource* m = (MemResource*)self;
    if (callback) callback->base.release(&callback->base);
    if (m->offset >= m->len) {
        *bytes_read = 0;
        return 0;
    }
    size_t remain = m->len - m->offset;
    size_t n = remain < (size_t)bytes_to_read ? remain : (size_t)bytes_to_read;
    memcpy(data_out, m->data + m->offset, n);
    m->offset += n;
    *bytes_read = (int)n;
    return 1;
}

static void CEF_CALLBACK mr_cancel(cef_resource_handler_t* self) { (void)self; }

static cef_resource_handler_t* make_mem_resource(const void* bytes, size_t len, const char* mime, int status) {
    MemResource* m = (MemResource*)calloc(1, sizeof(MemResource));
    if (!m) return NULL;
    m->refs = 1;
    m->status = status;
    strncpy(m->mime, mime, sizeof(m->mime) - 1);
    if (bytes && len > 0) {
        m->data = (unsigned char*)malloc(len);
        if (m->data) {
            memcpy(m->data, bytes, len);
            m->len = len;
        }
    }
    m->handler.base.size = sizeof(cef_resource_handler_t);
    m->handler.base.add_ref = mr_add_ref;
    m->handler.base.release = mr_release;
    m->handler.base.has_one_ref = mr_one;
    m->handler.base.has_at_least_one_ref = mr_any;
    m->handler.open = mr_open;
    m->handler.get_response_headers = mr_get_headers;
    m->handler.read = mr_read;
    m->handler.cancel = mr_cancel;
    return &m->handler;
}

static cef_resource_handler_t* serve_local_file(const char* dir, const char* rel) {
    if (!dir[0] || !rel || strstr(rel, "..") || strchr(rel, '/') || strchr(rel, '\\')) {
        return make_mem_resource("", 0, "text/plain", 404);
    }
    char full[MAX_PATH * 2];
    snprintf(full, sizeof(full), "%s\\%s", dir, rel);
    FILE* f = fopen(full, "rb");
    if (!f) return make_mem_resource("", 0, "text/plain", 404);
    fseek(f, 0, SEEK_END);
    long sz = ftell(f);
    if (sz <= 0 || sz > 64 * 1024 * 1024) {
        fclose(f);
        return make_mem_resource("", 0, "text/plain", 404);
    }
    fseek(f, 0, SEEK_SET);
    unsigned char* buf = (unsigned char*)malloc((size_t)sz);
    if (!buf) {
        fclose(f);
        return make_mem_resource("", 0, "text/plain", 500);
    }
    size_t got = fread(buf, 1, (size_t)sz, f);
    fclose(f);
    const char* mime = "application/octet-stream";
    if (strstr(rel, ".png")) mime = "image/png";
    else if (strstr(rel, ".jpg") || strstr(rel, ".jpeg")) mime = "image/jpeg";
    else if (strstr(rel, ".gif")) mime = "image/gif";
    cef_resource_handler_t* h = make_mem_resource(buf, got, mime, 200);
    free(buf);
    return h;
}

// ---------- TabClient combining all CEF handlers ----------

typedef struct TabClient {
    cef_client_t client;
    cef_life_span_handler_t life;
    cef_display_handler_t display;
    cef_load_handler_t load;
    cef_request_handler_t req;
    cef_resource_request_handler_t res_req;
    cef_download_handler_t download;
    cef_find_handler_t find;
    cef_context_menu_handler_t ctx_menu;
    cef_permission_handler_t perm;
    cef_keyboard_handler_t keyboard;
    volatile LONG refs;
    uint64_t tab_id;
    int is_shell;
} TabClient;

static void CEF_CALLBACK rc_add_ref(cef_base_ref_counted_t* base) {
    InterlockedIncrement(&((TabClient*)base)->refs);
}
static int CEF_CALLBACK rc_release(cef_base_ref_counted_t* base) {
    TabClient* c = (TabClient*)base;
    if (InterlockedDecrement(&c->refs) == 0) {
        free(c);
        return 1;
    }
    return 0;
}
static int CEF_CALLBACK rc_one(cef_base_ref_counted_t* base) {
    return InterlockedCompareExchange(&((TabClient*)base)->refs, 0, 0) == 1;
}
static int CEF_CALLBACK rc_any(cef_base_ref_counted_t* base) {
    return InterlockedCompareExchange(&((TabClient*)base)->refs, 0, 0) > 0;
}

#define SUB_TO_CLIENT(ptr, field) ((TabClient*)((char*)(ptr) - offsetof(TabClient, field)))
#define DEF_SUB_RC(prefix, field) \
    static void CEF_CALLBACK prefix##_add_ref(cef_base_ref_counted_t* b) { rc_add_ref(&SUB_TO_CLIENT(b, field)->client.base); } \
    static int CEF_CALLBACK prefix##_release(cef_base_ref_counted_t* b) { return rc_release(&SUB_TO_CLIENT(b, field)->client.base); } \
    static int CEF_CALLBACK prefix##_one(cef_base_ref_counted_t* b) { return rc_one(&SUB_TO_CLIENT(b, field)->client.base); } \
    static int CEF_CALLBACK prefix##_any(cef_base_ref_counted_t* b) { return rc_any(&SUB_TO_CLIENT(b, field)->client.base); }

DEF_SUB_RC(life, life)
DEF_SUB_RC(disp, display)
DEF_SUB_RC(load, load)
DEF_SUB_RC(req, req)
DEF_SUB_RC(res, res_req)
DEF_SUB_RC(dl, download)
DEF_SUB_RC(fnd, find)
DEF_SUB_RC(cm, ctx_menu)
DEF_SUB_RC(pm, perm)
DEF_SUB_RC(kb, keyboard)

// LifeSpan
static int CEF_CALLBACK on_before_popup(
    cef_life_span_handler_t* self,
    cef_browser_t* browser,
    cef_frame_t* frame,
    int popup_id,
    const cef_string_t* target_url,
    const cef_string_t* target_frame_name,
    cef_window_open_disposition_t target_disposition,
    int user_gesture,
    const cef_popup_features_t* popupFeatures,
    cef_window_info_t* windowInfo,
    cef_client_t** client,
    cef_browser_settings_t* settings,
    cef_dictionary_value_t** extra_info,
    int* no_javascript_access
) {
    (void)popup_id; (void)target_frame_name; (void)target_disposition;
    (void)popupFeatures; (void)windowInfo; (void)client; (void)settings;
    (void)extra_info; (void)no_javascript_access;
    TabClient* c = SUB_TO_CLIENT(self, life);
    if (!c->is_shell && user_gesture && target_url && g_cb) {
        emit_utf16(c->tab_id, 9, target_url);
    }
    if (frame) frame->base.release(&frame->base);
    browser->base.release(&browser->base);
    return 1; // cancel external popup window; open as tab in Vesper
}

static void CEF_CALLBACK on_after_created(cef_life_span_handler_t* self, cef_browser_t* browser) {
    TabClient* c = SUB_TO_CLIENT(self, life);
    TabSlot* slot = find_slot(c->tab_id);
    if (slot) {
        browser->base.add_ref(&browser->base);
        slot->browser = browser;
        cef_browser_host_t* host = browser->get_host(browser);
        if (host) {
            slot->hwnd = host->get_window_handle(host);
            host->base.release(&host->base);
        }
    }
    if (g_cb) g_cb(c->tab_id, 1, "");
    browser->base.release(&browser->base);
}

static int CEF_CALLBACK do_close(cef_life_span_handler_t* self, cef_browser_t* browser) {
    TabClient* c = SUB_TO_CLIENT(self, life);
    TabSlot* slot = find_slot(c->tab_id);
    if (slot && slot->hwnd) {
        HWND child = slot->hwnd;
        slot->hwnd = NULL;
        DestroyWindow(child);
    }
    browser->base.release(&browser->base);
    return 1;
}

static void CEF_CALLBACK on_before_close(cef_life_span_handler_t* self, cef_browser_t* browser) {
    TabClient* c = SUB_TO_CLIENT(self, life);
    TabSlot* slot = find_slot(c->tab_id);
    if (slot) {
        if (slot->browser) {
            slot->browser->base.release(&slot->browser->base);
            slot->browser = NULL;
        }
        slot->hwnd = NULL;
        slot->alive = 0;
    }
    if (g_cb) g_cb(c->tab_id, 2, "");
    browser->base.release(&browser->base);
}

// Display
static void CEF_CALLBACK on_title_change(cef_display_handler_t* self, cef_browser_t* browser, const cef_string_t* title) {
    TabClient* c = SUB_TO_CLIENT(self, display);
    if (!c->is_shell) emit_utf16(c->tab_id, 3, title);
    browser->base.release(&browser->base);
}

static void CEF_CALLBACK on_address_change(cef_display_handler_t* self, cef_browser_t* browser, cef_frame_t* frame, const cef_string_t* url) {
    TabClient* c = SUB_TO_CLIENT(self, display);
    if (!c->is_shell && frame && frame->is_main(frame)) {
        emit_utf16(c->tab_id, 4, url);
    }
    if (frame) frame->base.release(&frame->base);
    browser->base.release(&browser->base);
}

static void CEF_CALLBACK on_favicon_urlchange(cef_display_handler_t* self, cef_browser_t* browser, cef_string_list_t icon_urls) {
    TabClient* c = SUB_TO_CLIENT(self, display);
    if (!c->is_shell && icon_urls && cef_string_list_size(icon_urls) > 0) {
        cef_string_t val;
        memset(&val, 0, sizeof(val));
        if (cef_string_list_value(icon_urls, 0, &val)) {
            emit_utf16(c->tab_id, 11, &val);
            cef_string_clear(&val);
        }
    }
    browser->base.release(&browser->base);
}

static int CEF_CALLBACK on_console_message(
    cef_display_handler_t* self,
    cef_browser_t* browser,
    cef_log_severity_t level,
    const cef_string_t* message,
    const cef_string_t* source,
    int line
) {
    (void)level; (void)source; (void)line;
    TabClient* c = SUB_TO_CLIENT(self, display);
    int suppress = 0;
    if (!c->is_shell && message && g_cb) {
        char* msg = cef_str_to_utf8(message);
        if (msg) {
            if (strncmp(msg, "__VSP_", 6) == 0) {
                g_cb(c->tab_id, 12, msg);
                suppress = 1;
            }
            free(msg);
        }
    }
    browser->base.release(&browser->base);
    return suppress;
}

static void CEF_CALLBACK on_media_access_change(
    cef_display_handler_t* self,
    cef_browser_t* browser,
    int has_video_access,
    int has_audio_access
) {
    TabClient* c = SUB_TO_CLIENT(self, display);
    if (!c->is_shell && g_cb) {
        g_cb(c->tab_id, 8, (has_video_access || has_audio_access) ? "media_on" : "media_off");
    }
    browser->base.release(&browser->base);
}

static void CEF_CALLBACK on_fullscreen_mode_change(
    cef_display_handler_t* self,
    cef_browser_t* browser,
    int fullscreen
) {
    TabClient* c = SUB_TO_CLIENT(self, display);
    if (!c->is_shell && g_cb) {
        g_cb(c->tab_id, 15, fullscreen ? "1" : "0");
    }
    browser->base.release(&browser->base);
}

// Keyboard shortcuts
static int CEF_CALLBACK on_pre_key_event(
    cef_keyboard_handler_t* self,
    cef_browser_t* browser,
    const cef_key_event_t* event,
    cef_event_handle_t os_event,
    int* is_keyboard_shortcut
) {
    (void)os_event;
    TabClient* c = SUB_TO_CLIENT(self, keyboard);
    int handled = 0;
    if (event && event->type == KEYEVENT_RAWKEYDOWN && g_key) {
        int vk = event->windows_key_code;
        uint32_t m = event->modifiers;
        int ctrl = (m & EVENTFLAG_CONTROL_DOWN) != 0;
        int alt = (m & EVENTFLAG_ALT_DOWN) != 0;
        if (ctrl || alt || vk == VK_F5 || vk == VK_F6 || vk == VK_F11 || vk == VK_ESCAPE) {
            if (g_key(c->tab_id, vk, m)) {
                if (is_keyboard_shortcut) *is_keyboard_shortcut = 1;
                handled = 1;
            }
        }
    }
    browser->base.release(&browser->base);
    return handled;
}

// Load
static void CEF_CALLBACK on_loading_state_change(cef_load_handler_t* self, cef_browser_t* browser, int isLoading, int canGoBack, int canGoForward) {
    TabClient* c = SUB_TO_CLIENT(self, load);
    if (g_cb) {
        char buf[32];
        snprintf(buf, sizeof(buf), "%d,%d,%d", isLoading ? 1 : 0, canGoBack ? 1 : 0, canGoForward ? 1 : 0);
        g_cb(c->tab_id, 5, buf);
    }
    browser->base.release(&browser->base);
}

// Request & ResourceRequest
static int CEF_CALLBACK on_before_browse(
    cef_request_handler_t* self,
    cef_browser_t* browser,
    cef_frame_t* frame,
    cef_request_t* request,
    int user_gesture,
    int is_redirect
) {
    (void)user_gesture; (void)is_redirect;
    TabClient* c = SUB_TO_CLIENT(self, req);
    int cancel = 0;
    char* url = cef_userfree_to_utf8(request->get_url(request));
    if (c->is_shell) {
        if (!url || strncmp(url, "https://vesper.internal/", 24) != 0) cancel = 1;
    } else if (frame && frame->is_main(frame)) {
        char* method = cef_userfree_to_utf8(request->get_method(request));
        if (method && _stricmp(method, "GET") != 0 && g_cb) {
            g_cb(c->tab_id, 8, "post");
        }
        free(method);
        if (url && g_policy) {
            int decision = g_policy(c->tab_id, 1, url);
            if (decision == 1) cancel = 1;
            else if (decision == 2) {
                cancel = 1;
                // Upgrade http:// -> https://
                if (strncmp(url, "http://", 7) == 0) {
                    size_t n = strlen(url) + 2;
                    char* up = (char*)malloc(n);
                    if (up) {
                        snprintf(up, n, "https://%s", url + 7);
                        cef_string_t cs;
                        utf8_to_cef(up, &cs);
                        frame->load_url(frame, &cs);
                        cef_string_clear(&cs);
                        free(up);
                    }
                }
            }
        }
    }
    free(url);
    if (frame) frame->base.release(&frame->base);
    request->base.release(&request->base);
    browser->base.release(&browser->base);
    return cancel;
}

static cef_resource_request_handler_t* CEF_CALLBACK get_resource_request_handler(
    cef_request_handler_t* self,
    cef_browser_t* browser,
    cef_frame_t* frame,
    cef_request_t* request,
    int is_navigation,
    int is_download,
    const cef_string_t* request_initiator,
    int* disable_default_handling
) {
    (void)is_navigation; (void)is_download; (void)request_initiator; (void)disable_default_handling;
    TabClient* c = SUB_TO_CLIENT(self, req);
    if (frame) frame->base.release(&frame->base);
    if (request) request->base.release(&request->base);
    if (browser) browser->base.release(&browser->base);
    rc_add_ref(&c->client.base);
    return &c->res_req;
}

static cef_return_value_t CEF_CALLBACK on_before_resource_load(
    cef_resource_request_handler_t* self,
    cef_browser_t* browser,
    cef_frame_t* frame,
    cef_request_t* request,
    cef_callback_t* callback
) {
    TabClient* c = SUB_TO_CLIENT(self, res_req);
    cef_return_value_t ret = RV_CONTINUE;
    if (!c->is_shell && g_policy) {
        cef_resource_type_t rtype = request->get_resource_type(request);
        if (rtype != RT_MAIN_FRAME) {
            char* url = cef_userfree_to_utf8(request->get_url(request));
            if (url) {
                if (g_policy(c->tab_id, 2, url) != 0) {
                    ret = RV_CANCEL;
                }
                free(url);
            }
        }
        if (ret == RV_CONTINUE && g_policy(c->tab_id, 5, "") != 0) {
            cef_string_t k1, k2, v1;
            utf8_to_cef("DNT", &k1);
            utf8_to_cef("Sec-GPC", &k2);
            utf8_to_cef("1", &v1);
            request->set_header_by_name(request, &k1, &v1, 1);
            request->set_header_by_name(request, &k2, &v1, 1);
            cef_string_clear(&k1);
            cef_string_clear(&k2);
            cef_string_clear(&v1);
        }
    }
    if (callback) callback->base.release(&callback->base);
    if (frame) frame->base.release(&frame->base);
    if (request) request->base.release(&request->base);
    if (browser) browser->base.release(&browser->base);
    return ret;
}

static int trusted_ui_post(cef_request_t* request, cef_frame_t* frame) {
    if (!frame || !frame->is_main(frame)) return 0;
    char* method = cef_userfree_to_utf8(request->get_method(request));
    cef_string_t key;
    utf8_to_cef("Origin", &key);
    char* origin = cef_userfree_to_utf8(request->get_header_by_name(request, &key));
    cef_string_clear(&key);
    int ok = method && !strcmp(method, "POST") && origin && !strcmp(origin, "https://vesper.internal");
    free(origin);
    free(method);
    return ok;
}

static cef_resource_handler_t* CEF_CALLBACK get_resource_handler(
    cef_resource_request_handler_t* self,
    cef_browser_t* browser,
    cef_frame_t* frame,
    cef_request_t* request
) {
    TabClient* c = SUB_TO_CLIENT(self, res_req);
    cef_resource_handler_t* out = NULL;
    if (c->is_shell) {
        char* url = cef_userfree_to_utf8(request->get_url(request));
        if (url && strncmp(url, "https://vesper.internal/", 24) == 0) {
            const char* path = url + 24;
            // Strip query string
            char clean[256];
            size_t i = 0;
            while (path[i] && path[i] != '?' && i + 1 < sizeof(clean)) {
                clean[i] = path[i];
                i++;
            }
            clean[i] = 0;

            if (strcmp(clean, "index.html") == 0) {
                out = make_mem_resource(g_shell_html, g_shell_html_len, "text/html", 200);
            } else if (!strcmp(clean, "view.js")) {
                out = make_mem_resource(shell_script, shell_script_len, "application/javascript", 200);
            } else if (!strcmp(clean, "ipc") && !trusted_ui_post(request, frame)) {
                out = make_mem_resource("", 0, "text/plain", 403);
            } else if (strcmp(clean, "ipc") == 0) {
                cef_post_data_t* pd = request->get_post_data(request);
                if (pd) {
                    size_t cnt = pd->get_element_count(pd);
                    if (cnt > 0) {
                        cef_post_data_element_t* elems[8] = {0};
                        size_t n = cnt < 8 ? cnt : 8;
                        pd->get_elements(pd, &n, elems);
                        for (size_t k = 0; k < n; k++) {
                            if (k == 0 && elems[k]->get_type(elems[k]) == PDE_TYPE_BYTES) {
                                size_t bcount = elems[k]->get_bytes_count(elems[k]);
                                if (bcount > 0 && bcount < 512 * 1024) {
                                    char* body = (char*)malloc(bcount + 1);
                                    if (body) {
                                        size_t got = elems[k]->get_bytes(elems[k], bcount, body);
                                        body[got] = 0;
                                        if (g_cb) g_cb(0, 10, body);
                                        free(body);
                                    }
                                }
                            }
                            elems[k]->base.release(&elems[k]->base);
                        }
                    }
                    pd->base.release(&pd->base);
                }
                out = make_mem_resource("{}", 2, "application/json", 200);
            } else if (strncmp(clean, "builtin/", 8) == 0) {
                out = serve_local_file(g_builtin_dir, clean + 8);
            } else if (strncmp(clean, "local/", 6) == 0) {
                out = serve_local_file(g_local_dir, clean + 6);
            } else {
                out = make_mem_resource("", 0, "text/plain", 404);
            }
        }
        free(url);
    }
    if (frame) frame->base.release(&frame->base);
    if (request) request->base.release(&request->base);
    if (browser) browser->base.release(&browser->base);
    return out;
}

// Download
static int CEF_CALLBACK can_download(
    cef_download_handler_t* self,
    cef_browser_t* browser,
    const cef_string_t* url,
    const cef_string_t* request_method
) {
    (void)self; (void)url; (void)request_method;
    if (browser) browser->base.release(&browser->base);
    return 1;
}

static int CEF_CALLBACK on_before_download(
    cef_download_handler_t* self,
    cef_browser_t* browser,
    cef_download_item_t* item,
    const cef_string_t* suggested_name,
    cef_before_download_callback_t* callback
) {
    TabClient* c = SUB_TO_CLIENT(self, download);
    char* name = cef_str_to_utf8(suggested_name);
    int blocked = 0;
    if (g_policy && name) {
        blocked = g_policy(c->tab_id, 3, name) != 0;
    }
    if (!blocked && callback) {
        wchar_t dir[MAX_PATH];
        wchar_t full[MAX_PATH * 2];
        DWORD n = GetEnvironmentVariableW(L"USERPROFILE", dir, MAX_PATH - 16);
        if (n > 0 && n < MAX_PATH - 16) {
            wcscat(dir, L"\\Downloads");
            CreateDirectoryW(dir, NULL);
            // Sanitize suggested filename
            wchar_t safe[256];
            size_t si = 0;
            if (suggested_name && suggested_name->str && suggested_name->length > 0) {
                for (size_t i = 0; i < suggested_name->length && si < 240; i++) {
                    wchar_t ch = (wchar_t)suggested_name->str[i];
                    if (ch < 32 || ch == L'\\' || ch == L'/' || ch == L':' || ch == L'*' ||
                        ch == L'?' || ch == L'"' || ch == L'<' || ch == L'>' || ch == L'|') {
                        ch = L'_';
                    }
                    safe[si++] = ch;
                }
            }
            if (si == 0) {
                wcscpy(safe, L"download.bin");
            } else {
                safe[si] = 0;
            }
            // Split stem and extension for deduplication
            wchar_t* dot = wcsrchr(safe, L'.');
            wchar_t stem[256];
            wchar_t ext[64];
            if (dot && dot != safe && wcslen(dot) < 60) {
                size_t slen = (size_t)(dot - safe);
                wcsncpy(stem, safe, slen);
                stem[slen] = 0;
                wcscpy(ext, dot);
            } else {
                wcscpy(stem, safe);
                ext[0] = 0;
            }
            _snwprintf(full, MAX_PATH * 2 - 1, L"%s\\%s%s", dir, stem, ext);
            full[MAX_PATH * 2 - 1] = 0;
            for (int k = 1; k < 200 && GetFileAttributesW(full) != INVALID_FILE_ATTRIBUTES; k++) {
                _snwprintf(full, MAX_PATH * 2 - 1, L"%s\\%s (%d)%s", dir, stem, k, ext);
                full[MAX_PATH * 2 - 1] = 0;
            }
            cef_string_t dest;
            memset(&dest, 0, sizeof(dest));
            cef_string_from_wide(full, wcslen(full), &dest);
            callback->cont(callback, &dest, 0);
            cef_string_clear(&dest);
        } else {
            cef_string_t empty;
            memset(&empty, 0, sizeof(empty));
            callback->cont(callback, &empty, 1);
        }
    }
    free(name);
    if (callback) callback->base.release(&callback->base);
    if (item) item->base.release(&item->base);
    if (browser) browser->base.release(&browser->base);
    return 1;
}

// Active download callbacks (UI thread only)
typedef struct ActiveDl {
    uint32_t id;
    int paused;
    cef_download_item_callback_t* cb;
} ActiveDl;

static ActiveDl g_dls[16];

static void dl_store_cb(uint32_t id, cef_download_item_callback_t* cb, int finished) {
    for (int i = 0; i < 16; i++) {
        if (g_dls[i].id == id) {
            if (g_dls[i].cb) {
                g_dls[i].cb->base.release(&g_dls[i].cb->base);
                g_dls[i].cb = NULL;
            }
            if (finished) {
                g_dls[i].id = 0;
                g_dls[i].paused = 0;
            } else if (cb) {
                cb->base.add_ref(&cb->base);
                g_dls[i].cb = cb;
            }
            return;
        }
    }
    if (!finished && cb) {
        for (int i = 0; i < 16; i++) {
            if (g_dls[i].id == 0) {
                g_dls[i].id = id;
                g_dls[i].paused = 0;
                cb->base.add_ref(&cb->base);
                g_dls[i].cb = cb;
                return;
            }
        }
    }
}

static int dl_is_paused(uint32_t id) {
    for (int i = 0; i < 16; i++) {
        if (g_dls[i].id == id) return g_dls[i].paused;
    }
    return 0;
}

void vesper_cef_download_cmd(uint32_t dl_id, int cmd) {
    for (int i = 0; i < 16; i++) {
        if (g_dls[i].id == dl_id && g_dls[i].cb) {
            if (cmd == 0) {
                g_dls[i].cb->cancel(g_dls[i].cb);
                g_dls[i].paused = 0;
            } else if (cmd == 1) {
                g_dls[i].cb->pause(g_dls[i].cb);
                g_dls[i].paused = 1;
            } else if (cmd == 2) {
                g_dls[i].cb->resume(g_dls[i].cb);
                g_dls[i].paused = 0;
            }
            return;
        }
    }
}

static void CEF_CALLBACK on_download_updated(
    cef_download_handler_t* self,
    cef_browser_t* browser,
    cef_download_item_t* item,
    cef_download_item_callback_t* callback
) {
    TabClient* c = SUB_TO_CLIENT(self, download);
    if (item && g_cb) {
        char* path = cef_userfree_to_utf8(item->get_full_path(item));
        uint32_t dl_id = item->get_id(item);
        int done = item->is_complete(item) || item->is_canceled(item) || item->is_interrupted(item);
        dl_store_cb(dl_id, callback, done);
        if (path && path[0]) {
            const char* base = strrchr(path, '\\');
            const char* name = base ? base + 1 : path;
            const char* st = item->is_complete(item) ? "Completed"
                : item->is_canceled(item) ? "Canceled"
                : item->is_interrupted(item) ? "Interrupted"
                : dl_is_paused(dl_id) ? "Paused"
                : "Downloading";
            int pct = item->is_complete(item) ? 100 : item->get_percent_complete(item);
            char msg[1024];
            snprintf(msg, sizeof(msg), "%u|%s|%s|%d|%s", dl_id, name, st, pct, path);
            g_cb(c->tab_id, 7, msg);
        }
        free(path);
    }
    if (callback) callback->base.release(&callback->base);
    if (item) item->base.release(&item->base);
    if (browser) browser->base.release(&browser->base);
}

static void CEF_CALLBACK on_find_result(
    cef_find_handler_t* self,
    cef_browser_t* browser,
    int identifier,
    int count,
    const cef_rect_t* selectionRect,
    int activeMatchOrdinal,
    int finalUpdate
) {
    (void)identifier; (void)selectionRect; (void)finalUpdate;
    TabClient* c = SUB_TO_CLIENT(self, find);
    if (!c->is_shell && g_cb) {
        char msg[64];
        snprintf(msg, sizeof(msg), "%d|%d", activeMatchOrdinal, count);
        g_cb(c->tab_id, 13, msg);
    }
    if (browser) browser->base.release(&browser->base);
}

// Context menu (Right-click on web pages)
#define VSP_MENU_LINK_TAB    (MENU_ID_USER_FIRST + 1)
#define VSP_MENU_LINK_INCOG  (MENU_ID_USER_FIRST + 2)
#define VSP_MENU_LINK_COPY   (MENU_ID_USER_FIRST + 3)
#define VSP_MENU_IMG_TAB     (MENU_ID_USER_FIRST + 4)
#define VSP_MENU_IMG_SAVE    (MENU_ID_USER_FIRST + 5)
#define VSP_MENU_IMG_COPY    (MENU_ID_USER_FIRST + 6)
#define VSP_MENU_SEARCH_SEL  (MENU_ID_USER_FIRST + 7)

static void CEF_CALLBACK on_before_context_menu(
    cef_context_menu_handler_t* self,
    cef_browser_t* browser,
    cef_frame_t* frame,
    cef_context_menu_params_t* params,
    cef_menu_model_t* model
) {
    TabClient* c = SUB_TO_CLIENT(self, ctx_menu);
    if (!c->is_shell && params && model) {
        char* link = cef_userfree_to_utf8(params->get_link_url(params));
        char* src = cef_userfree_to_utf8(params->get_source_url(params));
        char* sel = cef_userfree_to_utf8(params->get_selection_text(params));
        int media_type = params->get_media_type(params);
        int pos = 0;

        if (link && link[0]) {
            cef_string_t l1, l2, l3;
            utf8_to_cef("Open link in new tab", &l1);
            utf8_to_cef("Open link in Incognito window", &l2);
            utf8_to_cef("Copy link address", &l3);
            model->insert_item_at(model, pos++, VSP_MENU_LINK_TAB, &l1);
            model->insert_item_at(model, pos++, VSP_MENU_LINK_INCOG, &l2);
            model->insert_item_at(model, pos++, VSP_MENU_LINK_COPY, &l3);
            model->insert_separator_at(model, pos++);
            cef_string_clear(&l1); cef_string_clear(&l2); cef_string_clear(&l3);
        }
        if (media_type == CM_MEDIATYPE_IMAGE && src && src[0]) {
            cef_string_t i1, i2, i3;
            utf8_to_cef("Open image in new tab", &i1);
            utf8_to_cef("Save image as...", &i2);
            utf8_to_cef("Copy image address", &i3);
            model->insert_item_at(model, pos++, VSP_MENU_IMG_TAB, &i1);
            model->insert_item_at(model, pos++, VSP_MENU_IMG_SAVE, &i2);
            model->insert_item_at(model, pos++, VSP_MENU_IMG_COPY, &i3);
            model->insert_separator_at(model, pos++);
            cef_string_clear(&i1); cef_string_clear(&i2); cef_string_clear(&i3);
        }
        if (sel && sel[0]) {
            char label[128];
            char short_sel[44];
            size_t slen = strlen(sel);
            size_t copy_n = slen > 36 ? 36 : slen;
            memcpy(short_sel, sel, copy_n);
            short_sel[copy_n] = 0;
            for (size_t k = 0; k < copy_n; k++) {
                if (short_sel[k] == '\r' || short_sel[k] == '\n' || short_sel[k] == '\t') short_sel[k] = ' ';
            }
            snprintf(label, sizeof(label), "Search web for \"%s%s\"", short_sel, slen > 36 ? "..." : "");
            cef_string_t s1;
            utf8_to_cef(label, &s1);
            model->insert_item_at(model, pos++, VSP_MENU_SEARCH_SEL, &s1);
            model->insert_separator_at(model, pos++);
            cef_string_clear(&s1);
        }
        free(link); free(src); free(sel);
    }
    if (model) model->base.release(&model->base);
    if (params) params->base.release(&params->base);
    if (frame) frame->base.release(&frame->base);
    if (browser) browser->base.release(&browser->base);
}

static int CEF_CALLBACK on_context_menu_command(
    cef_context_menu_handler_t* self,
    cef_browser_t* browser,
    cef_frame_t* frame,
    cef_context_menu_params_t* params,
    int command_id,
    cef_event_flags_t event_flags
) {
    (void)event_flags;
    TabClient* c = SUB_TO_CLIENT(self, ctx_menu);
    int handled = 0;
    if (!c->is_shell && params) {
        if (command_id == VSP_MENU_LINK_TAB || command_id == VSP_MENU_LINK_INCOG || command_id == VSP_MENU_LINK_COPY) {
            char* link = cef_userfree_to_utf8(params->get_link_url(params));
            if (link && link[0] && g_cb) {
                const char* pfx = (command_id == VSP_MENU_LINK_TAB) ? "tab|" : (command_id == VSP_MENU_LINK_INCOG) ? "incog|" : "copy|";
                size_t n = strlen(pfx) + strlen(link) + 1;
                char* msg = (char*)malloc(n);
                if (msg) { snprintf(msg, n, "%s%s", pfx, link); g_cb(c->tab_id, 14, msg); free(msg); }
                handled = 1;
            }
            free(link);
        } else if (command_id == VSP_MENU_IMG_TAB || command_id == VSP_MENU_IMG_COPY || command_id == VSP_MENU_IMG_SAVE) {
            char* src = cef_userfree_to_utf8(params->get_source_url(params));
            if (src && src[0]) {
                if (command_id == VSP_MENU_IMG_SAVE && browser) {
                    cef_browser_host_t* host = browser->get_host(browser);
                    if (host) {
                        cef_string_t cs;
                        utf8_to_cef(src, &cs);
                        host->start_download(host, &cs);
                        cef_string_clear(&cs);
                        host->base.release(&host->base);
                    }
                    handled = 1;
                } else if (g_cb) {
                    const char* pfx = (command_id == VSP_MENU_IMG_TAB) ? "tab|" : "copy|";
                    size_t n = strlen(pfx) + strlen(src) + 1;
                    char* msg = (char*)malloc(n);
                    if (msg) { snprintf(msg, n, "%s%s", pfx, src); g_cb(c->tab_id, 14, msg); free(msg); }
                    handled = 1;
                }
            }
            free(src);
        } else if (command_id == VSP_MENU_SEARCH_SEL) {
            char* sel = cef_userfree_to_utf8(params->get_selection_text(params));
            if (sel && sel[0] && g_cb) {
                size_t n = 7 + strlen(sel) + 1;
                char* msg = (char*)malloc(n);
                if (msg) { snprintf(msg, n, "search|%s", sel); g_cb(c->tab_id, 14, msg); free(msg); }
                handled = 1;
            }
            free(sel);
        }
    }
    if (params) params->base.release(&params->base);
    if (frame) frame->base.release(&frame->base);
    if (browser) browser->base.release(&browser->base);
    return handled;
}

// Permissions
static int CEF_CALLBACK on_request_media_access(
    cef_permission_handler_t* self,
    cef_browser_t* browser,
    cef_frame_t* frame,
    const cef_string_t* requesting_origin,
    uint32_t requested_permissions,
    cef_media_access_callback_t* callback
) {
    (void)requesting_origin;
    TabClient* c = SUB_TO_CLIENT(self, perm);
    int handled = 0;
    if (g_policy) {
        int deny_cam = (requested_permissions & CEF_MEDIA_PERMISSION_DEVICE_VIDEO_CAPTURE) && g_policy(c->tab_id, 4, "cam");
        int deny_mic = (requested_permissions & CEF_MEDIA_PERMISSION_DEVICE_AUDIO_CAPTURE) && g_policy(c->tab_id, 4, "mic");
        if (deny_cam || deny_mic) {
            if (callback) callback->cancel(callback);
            handled = 1;
        } else if (g_cb) {
            g_cb(c->tab_id, 8, "media");
        }
    }
    if (callback) callback->base.release(&callback->base);
    if (frame) frame->base.release(&frame->base);
    if (browser) browser->base.release(&browser->base);
    return handled;
}

static int CEF_CALLBACK on_show_permission_prompt(
    cef_permission_handler_t* self,
    cef_browser_t* browser,
    uint64_t prompt_id,
    const cef_string_t* requesting_origin,
    uint32_t requested_permissions,
    cef_permission_prompt_callback_t* callback
) {
    (void)prompt_id; (void)requesting_origin;
    TabClient* c = SUB_TO_CLIENT(self, perm);
    int handled = 0;
    if (g_policy) {
        int deny = 0;
        if ((requested_permissions & CEF_PERMISSION_TYPE_GEOLOCATION) && g_policy(c->tab_id, 4, "geo")) deny = 1;
        if ((requested_permissions & CEF_PERMISSION_TYPE_NOTIFICATIONS) && g_policy(c->tab_id, 4, "notify")) deny = 1;
        if ((requested_permissions & CEF_PERMISSION_TYPE_CAMERA_STREAM) && g_policy(c->tab_id, 4, "cam")) deny = 1;
        if ((requested_permissions & CEF_PERMISSION_TYPE_MIC_STREAM) && g_policy(c->tab_id, 4, "mic")) deny = 1;
        if (deny && callback) {
            callback->cont(callback, CEF_PERMISSION_RESULT_DENY);
            handled = 1;
        }
    }
    if (callback) callback->base.release(&callback->base);
    if (browser) browser->base.release(&browser->base);
    return handled;
}

// Client getters
static cef_life_span_handler_t* CEF_CALLBACK get_life(cef_client_t* s) { TabClient* c = (TabClient*)s; rc_add_ref(&c->client.base); return &c->life; }
static cef_display_handler_t* CEF_CALLBACK get_disp(cef_client_t* s) { TabClient* c = (TabClient*)s; rc_add_ref(&c->client.base); return &c->display; }
static cef_load_handler_t* CEF_CALLBACK get_load(cef_client_t* s) { TabClient* c = (TabClient*)s; rc_add_ref(&c->client.base); return &c->load; }
static cef_request_handler_t* CEF_CALLBACK get_req(cef_client_t* s) { TabClient* c = (TabClient*)s; rc_add_ref(&c->client.base); return &c->req; }
static cef_download_handler_t* CEF_CALLBACK get_dl(cef_client_t* s) { TabClient* c = (TabClient*)s; rc_add_ref(&c->client.base); return &c->download; }
static cef_find_handler_t* CEF_CALLBACK get_fnd(cef_client_t* s) { TabClient* c = (TabClient*)s; rc_add_ref(&c->client.base); return &c->find; }
static cef_context_menu_handler_t* CEF_CALLBACK get_cm(cef_client_t* s) { TabClient* c = (TabClient*)s; rc_add_ref(&c->client.base); return &c->ctx_menu; }
static cef_permission_handler_t* CEF_CALLBACK get_pm(cef_client_t* s) { TabClient* c = (TabClient*)s; rc_add_ref(&c->client.base); return &c->perm; }
static cef_keyboard_handler_t* CEF_CALLBACK get_kb(cef_client_t* s) { TabClient* c = (TabClient*)s; rc_add_ref(&c->client.base); return &c->keyboard; }

static TabClient* create_tab_client(uint64_t tab_id, int is_shell) {
    TabClient* c = (TabClient*)calloc(1, sizeof(TabClient));
    if (!c) return NULL;
    c->refs = 1;
    c->tab_id = tab_id;
    c->is_shell = is_shell;

    c->client.base.size = sizeof(cef_client_t);
    c->client.base.add_ref = rc_add_ref;
    c->client.base.release = rc_release;
    c->client.base.has_one_ref = rc_one;
    c->client.base.has_at_least_one_ref = rc_any;
    c->client.get_life_span_handler = get_life;
    c->client.get_display_handler = get_disp;
    c->client.get_load_handler = get_load;
    c->client.get_request_handler = get_req;
    c->client.get_keyboard_handler = get_kb;
    if (!is_shell) {
        c->client.get_download_handler = get_dl;
        c->client.get_find_handler = get_fnd;
        c->client.get_context_menu_handler = get_cm;
        c->client.get_permission_handler = get_pm;
    }

    c->life.base.size = sizeof(cef_life_span_handler_t);
    c->life.base.add_ref = life_add_ref; c->life.base.release = life_release;
    c->life.base.has_one_ref = life_one; c->life.base.has_at_least_one_ref = life_any;
    c->life.on_before_popup = on_before_popup;
    c->life.on_after_created = on_after_created;
    c->life.do_close = do_close;
    c->life.on_before_close = on_before_close;

    c->display.base.size = sizeof(cef_display_handler_t);
    c->display.base.add_ref = disp_add_ref; c->display.base.release = disp_release;
    c->display.base.has_one_ref = disp_one; c->display.base.has_at_least_one_ref = disp_any;
    c->display.on_title_change = on_title_change;
    c->display.on_address_change = on_address_change;
    c->display.on_favicon_urlchange = on_favicon_urlchange;
    c->display.on_console_message = on_console_message;
    c->display.on_media_access_change = on_media_access_change;
    c->display.on_fullscreen_mode_change = on_fullscreen_mode_change;

    c->keyboard.base.size = sizeof(cef_keyboard_handler_t);
    c->keyboard.base.add_ref = kb_add_ref; c->keyboard.base.release = kb_release;
    c->keyboard.base.has_one_ref = kb_one; c->keyboard.base.has_at_least_one_ref = kb_any;
    c->keyboard.on_pre_key_event = on_pre_key_event;

    c->load.base.size = sizeof(cef_load_handler_t);
    c->load.base.add_ref = load_add_ref; c->load.base.release = load_release;
    c->load.base.has_one_ref = load_one; c->load.base.has_at_least_one_ref = load_any;
    c->load.on_loading_state_change = on_loading_state_change;

    c->req.base.size = sizeof(cef_request_handler_t);
    c->req.base.add_ref = req_add_ref; c->req.base.release = req_release;
    c->req.base.has_one_ref = req_one; c->req.base.has_at_least_one_ref = req_any;
    c->req.on_before_browse = on_before_browse;
    c->req.get_resource_request_handler = get_resource_request_handler;

    c->res_req.base.size = sizeof(cef_resource_request_handler_t);
    c->res_req.base.add_ref = res_add_ref; c->res_req.base.release = res_release;
    c->res_req.base.has_one_ref = res_one; c->res_req.base.has_at_least_one_ref = res_any;
    c->res_req.on_before_resource_load = on_before_resource_load;
    c->res_req.get_resource_handler = get_resource_handler;

    c->download.base.size = sizeof(cef_download_handler_t);
    c->download.base.add_ref = dl_add_ref; c->download.base.release = dl_release;
    c->download.base.has_one_ref = dl_one; c->download.base.has_at_least_one_ref = dl_any;
    c->download.can_download = can_download;
    c->download.on_before_download = on_before_download;
    c->download.on_download_updated = on_download_updated;

    c->find.base.size = sizeof(cef_find_handler_t);
    c->find.base.add_ref = fnd_add_ref; c->find.base.release = fnd_release;
    c->find.base.has_one_ref = fnd_one; c->find.base.has_at_least_one_ref = fnd_any;
    c->find.on_find_result = on_find_result;

    c->ctx_menu.base.size = sizeof(cef_context_menu_handler_t);
    c->ctx_menu.base.add_ref = cm_add_ref; c->ctx_menu.base.release = cm_release;
    c->ctx_menu.base.has_one_ref = cm_one; c->ctx_menu.base.has_at_least_one_ref = cm_any;
    c->ctx_menu.on_before_context_menu = on_before_context_menu;
    c->ctx_menu.on_context_menu_command = on_context_menu_command;

    c->perm.base.size = sizeof(cef_permission_handler_t);
    c->perm.base.add_ref = pm_add_ref; c->perm.base.release = pm_release;
    c->perm.base.has_one_ref = pm_one; c->perm.base.has_at_least_one_ref = pm_any;
    c->perm.on_request_media_access_permission = on_request_media_access;
    c->perm.on_show_permission_prompt = on_show_permission_prompt;

    return c;
}

// ---------- Public bridge API ----------

void vesper_cef_set_shell_assets(const char* html, size_t html_len, const char* script, size_t script_len, const char* builtin_dir, const char* local_dir) {
    shell_script = script;
    shell_script_len = script_len;
    free(g_shell_html);
    g_shell_html = (char*)malloc(html_len + 1);
    if (g_shell_html) {
        memcpy(g_shell_html, html, html_len);
        g_shell_html[html_len] = 0;
        g_shell_html_len = html_len;
    }
    if (builtin_dir) strncpy(g_builtin_dir, builtin_dir, sizeof(g_builtin_dir) - 1);
    if (local_dir) strncpy(g_local_dir, local_dir, sizeof(g_local_dir) - 1);
}

int vesper_cef_execute_process(void* h_instance, void* sandbox_info) {
    cef_api_hash(CEF_API_VERSION, 0);
    cef_main_args_t args;
    memset(&args, 0, sizeof(args));
    args.instance = h_instance ? (HINSTANCE)h_instance : GetModuleHandleW(NULL);
    return cef_execute_process(&args, NULL, sandbox_info);
}

int vesper_cef_init(
    void* h_instance,
    const char* cache_dir,
    void* sandbox_info,
    VesperCefCallback cb,
    VesperPolicyCallback policy_cb,
    VesperKeyCallback key_cb
) {
    g_cb = cb;
    g_policy = policy_cb;
    g_key = key_cb;
    cef_api_hash(CEF_API_VERSION, 0);
    cef_main_args_t args;
    memset(&args, 0, sizeof(args));
    args.instance = h_instance ? (HINSTANCE)h_instance : GetModuleHandleW(NULL);

    cef_settings_t settings;
    memset(&settings, 0, sizeof(settings));
    settings.size = sizeof(cef_settings_t);
    settings.no_sandbox = (sandbox_info == NULL) ? 1 : 0;
    settings.multi_threaded_message_loop = 0;
    settings.log_severity = LOGSEVERITY_DISABLE;
    settings.persist_session_cookies = 0;
    settings.background_color = 0xFF1D1F24;
    if (cache_dir && cache_dir[0]) {
        utf8_to_cef(cache_dir, &settings.root_cache_path);
        utf8_to_cef(cache_dir, &settings.cache_path);
        char log_path[MAX_PATH * 2];
        snprintf(log_path, sizeof(log_path), "%s\\vesper_cef.log", cache_dir);
        utf8_to_cef(log_path, &settings.log_file);
    }

    int ok = cef_initialize(&args, &settings, NULL, sandbox_info);
    cef_string_clear(&settings.root_cache_path);
    cef_string_clear(&settings.cache_path);
    cef_string_clear(&settings.log_file);
    return ok;
}

int vesper_cef_create_tab(uint64_t tab_id, int is_shell, void* parent_hwnd, int x, int y, int w, int h, const char* url_utf8) {
    TabSlot* slot = alloc_slot(tab_id, is_shell);
    if (!slot) return 0;

    cef_window_info_t info;
    memset(&info, 0, sizeof(info));
    info.size = sizeof(cef_window_info_t);
    info.style = WS_CHILD | WS_CLIPCHILDREN | WS_CLIPSIBLINGS | WS_TABSTOP | WS_VISIBLE;
    info.parent_window = (HWND)parent_hwnd;
    info.bounds.x = x;
    info.bounds.y = y;
    info.bounds.width = w > 1 ? w : 1;
    info.bounds.height = h > 1 ? h : 1;
    info.runtime_style = CEF_RUNTIME_STYLE_ALLOY;

    cef_browser_settings_t bset;
    memset(&bset, 0, sizeof(bset));
    bset.size = sizeof(cef_browser_settings_t);
    bset.background_color = 0xFF1D1F24;

    cef_string_t url;
    utf8_to_cef(url_utf8, &url);

    TabClient* client = create_tab_client(tab_id, is_shell);
    int ok = cef_browser_host_create_browser(&info, &client->client, &url, &bset, NULL, NULL);
    cef_string_clear(&url);
    if (!ok) slot->alive = 0;
    return ok;
}

void vesper_cef_navigate(uint64_t tab_id, const char* url_utf8) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot || !slot->browser) return;
    cef_frame_t* frame = slot->browser->get_main_frame(slot->browser);
    if (frame) {
        cef_string_t url;
        utf8_to_cef(url_utf8, &url);
        frame->load_url(frame, &url);
        cef_string_clear(&url);
        frame->base.release(&frame->base);
    }
}

void vesper_cef_exec_js(uint64_t tab_id, const char* js_utf8) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot || !slot->browser || !js_utf8) return;
    cef_frame_t* frame = slot->browser->get_main_frame(slot->browser);
    if (frame) {
        cef_string_t code, url;
        utf8_to_cef(js_utf8, &code);
        memset(&url, 0, sizeof(url));
        frame->execute_java_script(frame, &code, &url, 0);
        cef_string_clear(&code);
        frame->base.release(&frame->base);
    }
}

void vesper_cef_resize(uint64_t tab_id, int x, int y, int w, int h, int visible) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot) return;
    if (slot->hwnd) {
        HWND z = (tab_id == 0) ? HWND_BOTTOM : HWND_TOP;
        UINT flags = SWP_NOACTIVATE | (visible ? SWP_SHOWWINDOW : (SWP_HIDEWINDOW | SWP_NOZORDER));
        SetWindowPos(
            slot->hwnd,
            z,
            x, y,
            w > 1 ? w : 1,
            h > 1 ? h : 1,
            flags
        );
    }
    if (slot->browser) {
        cef_browser_host_t* host = slot->browser->get_host(slot->browser);
        if (host) {
            host->was_hidden(host, visible ? 0 : 1);
            if (visible) {
                host->was_resized(host);
            }
            host->base.release(&host->base);
        }
    }
}

void vesper_cef_set_shell_hole(int full_w, int full_h, int hx, int hy, int hw, int hh, int enable) {
    TabSlot* slot = find_slot(0);
    if (!slot || !slot->hwnd) return;
    if (!enable || hw <= 0 || hh <= 0) {
        SetWindowRgn(slot->hwnd, NULL, TRUE);
        return;
    }
    HRGN r_full = CreateRectRgn(0, 0, full_w > 1 ? full_w : 1, full_h > 1 ? full_h : 1);
    HRGN r_hole = CreateRectRgn(hx, hy, hx + hw, hy + hh);
    if (r_full && r_hole) {
        CombineRgn(r_full, r_full, r_hole, RGN_DIFF);
        DeleteObject(r_hole);
        if (!SetWindowRgn(slot->hwnd, r_full, TRUE)) {
            DeleteObject(r_full);
        }
    } else {
        if (r_full) DeleteObject(r_full);
        if (r_hole) DeleteObject(r_hole);
    }
}

void vesper_cef_focus(uint64_t tab_id) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot || !slot->browser) return;
    cef_browser_host_t* host = slot->browser->get_host(slot->browser);
    if (host) {
        host->set_focus(host, 1);
        host->base.release(&host->base);
    }
}

void vesper_cef_close_tab(uint64_t tab_id) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot || !slot->browser) return;
    cef_browser_host_t* host = slot->browser->get_host(slot->browser);
    if (host) {
        host->close_browser(host, 1);
        host->base.release(&host->base);
    }
}

void vesper_cef_nav_cmd(uint64_t tab_id, int cmd) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot || !slot->browser) return;
    if (cmd == 0) slot->browser->go_back(slot->browser);
    else if (cmd == 1) slot->browser->go_forward(slot->browser);
    else if (cmd == 2) slot->browser->reload(slot->browser);
    else if (cmd == 3) slot->browser->reload_ignore_cache(slot->browser);
    else if (cmd == 4) slot->browser->stop_load(slot->browser);
}

void vesper_cef_set_muted(uint64_t tab_id, int muted) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot || !slot->browser) return;
    cef_browser_host_t* host = slot->browser->get_host(slot->browser);
    if (host) {
        host->set_audio_muted(host, muted ? 1 : 0);
        host->base.release(&host->base);
    }
}

void vesper_cef_set_zoom(uint64_t tab_id, double delta, int reset) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot || !slot->browser) return;
    cef_browser_host_t* host = slot->browser->get_host(slot->browser);
    if (host) {
        double cur = reset ? 0.0 : (host->get_zoom_level(host) + delta);
        if (cur < -3.0) cur = -3.0;
        if (cur > 5.0) cur = 5.0;
        host->set_zoom_level(host, cur);
        host->base.release(&host->base);
    }
}

void vesper_cef_find(uint64_t tab_id, const char* text_utf8, int forward, int find_next) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot || !slot->browser) return;
    cef_browser_host_t* host = slot->browser->get_host(slot->browser);
    if (host) {
        cef_string_t q;
        utf8_to_cef(text_utf8 ? text_utf8 : "", &q);
        host->find(host, &q, forward ? 1 : 0, 0, find_next ? 1 : 0);
        cef_string_clear(&q);
        host->base.release(&host->base);
    }
}

void vesper_cef_stop_find(uint64_t tab_id) {
    TabSlot* slot = find_slot(tab_id);
    if (!slot || !slot->browser) return;
    cef_browser_host_t* host = slot->browser->get_host(slot->browser);
    if (host) {
        host->stop_finding(host, 1);
        host->base.release(&host->base);
    }
}

void vesper_cef_clear_cookies(void) {
    cef_cookie_manager_t* mgr = cef_cookie_manager_get_global_manager(NULL);
    if (mgr) {
        mgr->delete_cookies(mgr, NULL, NULL, NULL);
        mgr->base.release(&mgr->base);
    }
}

int vesper_cef_open_count(void) {
    int n = 0;
    for (int i = 0; i < MAX_SLOTS; i++) {
        if (g_slots[i].alive) n++;
    }
    return n;
}

void vesper_cef_close_all(void) {
    for (int i = 0; i < MAX_SLOTS; i++) {
        if (g_slots[i].alive && g_slots[i].browser) {
            cef_browser_host_t* host = g_slots[i].browser->get_host(g_slots[i].browser);
            if (host) {
                host->close_browser(host, 1);
                host->base.release(&host->base);
            }
        }
    }
}

void vesper_cef_do_work(void) { cef_do_message_loop_work(); }
void vesper_cef_run_loop(void) { cef_run_message_loop(); }
void vesper_cef_quit_loop(void) { cef_quit_message_loop(); }
void vesper_cef_shutdown(void) { cef_shutdown(); }
