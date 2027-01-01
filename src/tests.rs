use crate::{cef, profile, saver, security};
use profile::{Link, Profile};

#[test]
fn addresses_and_operators() {
    security::sync_flags(&profile::Options::default());
    for (s, expected) in [
        ("localhost:8000/a", "http://localhost:8000/a"),
        ("[::1]:8080", "http://[::1]:8080/"),
        ("127.0.0.1", "http://127.0.0.1/"),
        ("example.org:9443/x", "https://example.org:9443/x"),
        ("example.org", "https://example.org/"),
        (
            "site:example.org rust",
            "https://www.google.com/search?q=site%3Aexample.org+rust",
        ),
    ] {
        assert_eq!(cef::resolve(s, 0, true).as_deref(), Some(expected));
    }
    assert!(cef::resolve("not a shortcut", 0, false).is_none());
    assert!(cef::resolve("місяць", 1, true)
        .unwrap()
        .starts_with("https://duckduckgo.com/?q="));
    assert!(cef::resolve("rust", 2, true)
        .unwrap()
        .starts_with("https://www.bing.com/search?q="));
}

#[test]
fn reject_external_schemes_and_credentials() {
    for url in [
        "",
        "file:///C:/",
        "mailto:a@b.com",
        "javascript:alert(1)",
        "https://a:b@host.example",
        "data:text/html,hi",
        "https://",
        "ftp://example.com",
        "C:\\Temp\\a.txt",
    ] {
        assert!(!cef::is_site(url));
        assert_eq!(cef::resolve(url, 0, true), None, "{url}");
    }
}

#[test]
fn saver_exception_hosts_and_matching() {
    for (s, expected) in [
        ("example.org", Some("example.org")),
        ("https://Mail.Example.org/inbox", Some("mail.example.org")),
        ("[*.]example.org", Some("example.org")),
        ("*.example.org", Some("example.org")),
        ("localhost:8080", Some("localhost")),
        ("", None),
        ("a b.org", None),
        ("user@example.org", None),
        ("file:///C:/", None),
        ("*", None),
    ] {
        assert_eq!(saver::host(s).as_deref(), expected, "{s}");
    }
    let list = vec!["example.org".to_string()];
    assert!(saver::matches_site("https://example.org/a", &list));
    assert!(saver::matches_site("https://www.example.org/", &list));
    assert!(!saver::matches_site("https://badexample.org/", &list));
    assert!(saver::matches_site("not a url", &list));
}

#[test]
fn saver_modes_and_old_profiles() {
    use saver::Mode;
    assert_eq!(Mode::Off.minutes(false), None);
    assert_eq!(Mode::Balanced.minutes(false), Some(30));
    assert_eq!(Mode::Balanced.minutes(true), Some(5));
    assert_eq!(Mode::Maximum.minutes(true), Some(1));
    let old: Profile = serde_json::from_str(
        r#"{"prefs":{"theme":1,"sleep":15},"tabs":[{"title":"A","url":"https://example.org/"}]}"#,
    )
    .unwrap();
    assert_eq!(old.prefs.saver, Mode::Balanced);
    assert!(!old.tabs[0].pinned);
    let odd: Profile =
        serde_json::from_str(r#"{"prefs":{"theme":2,"saver":"turbo"},"notes":"x"}"#).unwrap();
    assert_eq!(odd.prefs.saver, Mode::Balanced);
    assert_eq!(odd.notes, "x");
}

#[test]
fn security_bidi_https_filters_strict_and_downloads() {
    let spoof = "https://example.org/\u{202E}txt.exe";
    assert!(security::has_bidi(spoof));
    assert!(!cef::is_site(spoof));
    assert_eq!(cef::resolve(spoof, 0, true), None);

    assert_eq!(
        security::upgrade_https("http://example.org/a").as_deref(),
        Some("https://example.org/a")
    );
    assert_eq!(security::upgrade_https("http://localhost:8080/a"), None);
    assert_eq!(security::upgrade_https("http://127.0.0.1/p1"), None);

    let mut opts = profile::Options::default();
    opts.tracking_level = 1;
    security::sync_flags(&opts);
    assert!(security::should_block_subresource(
        "https://pagead2.googlesyndication.com/pagead/js/adsbygoogle.js"
    ));
    assert!(security::should_block_subresource(
        "https://www.google-analytics.com/analytics.js"
    ));
    assert!(!security::should_block_subresource("https://github.com/"));
    assert!(!security::should_block_subresource(
        "https://pixel.bluekai.com/t.gif"
    ));
    opts.tracking_level = 2;
    security::sync_flags(&opts);
    assert!(security::should_block_subresource(
        "https://pixel.bluekai.com/t.gif"
    ));

    assert!(security::is_risky_download("C:\\Downloads\\setup.EXE"));
    assert!(security::is_risky_download("https://a.test/run.ps1?v=1"));
    assert!(!security::is_risky_download("C:\\Downloads\\photo.png"));
}

#[test]
fn security_dpapi_profile_encryption_and_memory_history() {
    let raw = b"secret vesper cef profile";
    let enc = security::protect_bytes(raw).expect("DPAPI protect");
    assert!(enc.starts_with(b"VSP1"));
    assert_eq!(security::unprotect_bytes(&enc).as_deref(), Some(&raw[..]));

    let root = std::env::temp_dir().join(format!(
        "vesper-cef-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let mut p = Profile::default();
    p.prefs.encrypt_profile = true;
    p.prefs.memory_history = true;
    p.notes = "Private CEF note".into();
    p.history.push(Link::new("Example", "https://example.org/"));
    p.save(&root).unwrap();
    let on_disk = std::fs::read(root.join("profile.json")).unwrap();
    assert!(on_disk.starts_with(b"VSP1"));
    let loaded = Profile::load(&root).unwrap();
    assert_eq!(loaded.notes, "Private CEF note");
    assert!(loaded.history.is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vault_dpapi_themes_and_search_pos() {
    let mut o = profile::Options::default();
    o.theme = 3;
    o.search_pos = 1;
    o.wallpaper = 3;
    o.sanitize();
    assert_eq!(o.theme, 3);
    assert_eq!(o.search_pos, 1);
    assert_eq!(o.wallpaper, 3);

    o.theme = 9;
    o.search_pos = 9;
    o.wallpaper = 4; // empty custom -> falls back to 0
    o.sanitize();
    assert_eq!(o.theme, 0);
    assert_eq!(o.search_pos, 2);
    assert_eq!(o.wallpaper, 0);

    let root = std::env::temp_dir().join(format!(
        "vesper-vault-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&root).unwrap();
    let entries = vec![profile::VaultEntry {
        id: 1,
        site: "github.com".into(),
        username: "e3x4i".into(),
        password: "SuperSecretPassword!99".into(),
        updated: 1700000000,
    }];
    profile::save_vault(&root, &entries).unwrap();
    let raw = std::fs::read(root.join("vault.dpapi")).unwrap();
    assert!(raw.starts_with(b"VSP1"));
    assert!(!String::from_utf8_lossy(&raw).contains("SuperSecretPassword"));
    let loaded = profile::load_vault(&root);
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].site, "github.com");
    assert_eq!(loaded[0].password, "SuperSecretPassword!99");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn vault_list_contains_metadata_only() {
    let entry = profile::VaultEntry {
        id: 42, site: "example.org".into(), username: "test".into(),
        password: "fixture-only".into(), updated: 0,
    };
    let summary = crate::vault_summary(&entry);
    assert_eq!(summary["id"], 42);
    assert!(summary.get("password").is_none());
    assert!(!summary.to_string().contains("fixture-only"));
}

#[test]
fn vault_fill_requires_matching_https_site() {
    for url in ["http://example.org", "https://unrelated.test", "https://example.org.invalid"] {
        assert!(crate::fill_origin("example.org", url).is_none());
    }
    assert_eq!(crate::fill_origin("example.org", "https://example.org/login").as_deref(), Some("https://example.org"));
    assert!(crate::fill_origin("example.org", "https://www.example.org").is_some());
}

#[test]
fn login_accounts_are_origin_scoped() {
    let page=url::Url::parse("https://www.example.org:8443/login").unwrap();
    let site=crate::login_site(&page).unwrap();
    assert_eq!(site,"www.example.org:8443");
    assert!(crate::login_origin(&site,page.as_str()).is_some());
    assert!(crate::login_origin(&site,"https://example.org").is_none());
    let mut vault=Vec::new();
    for (id,site) in [(1,"example.org"),(2,"https://example.org/login"),(3,"other.org")] {
        vault.push(crate::profile::VaultEntry{id,site:site.into(),username:format!("user{id}"),password:"test".into(),..Default::default()});
    }
    assert_eq!(crate::login_accounts(&vault,"https://example.org/path").len(),2);
    assert_eq!(crate::login_accounts(&vault,"https://other.org"),vec![(3,"user3".into())]);
    for url in ["http://example.org","https://example.org:444","https://evil.example.org","https://example.org.evil.org","https://example.org@evil.org"] {
        assert!(crate::login_accounts(&vault,url).is_empty());
    }
}

#[test]
fn login_grant_is_scoped_and_expires() {
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let site = "https://example.org";
    let grant = crate::LoginGrant { tab: 3, entry: 7, origin: site.into(), verified: now };
    assert!(grant.permits(3, 7, site, now + Duration::from_millis(19999)));
    assert!(!grant.permits(3, 7, site, now + Duration::from_secs(20)));
    assert!(!grant.permits(4, 7, site, now));
    assert!(!grant.permits(3, 8, site, now));
    assert!(!grant.permits(3, 7, "https://other.org", now));
}
