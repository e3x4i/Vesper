using System;
using CefSharp;
using CefSharp.Handler;

namespace Vesper {
    partial class Browser {
        void OpenLink(PageView view,string url,bool gesture){
            var opener=view.OwnerTab;
            if(!gesture || opener==null || !Profile.Web(url))return;
            Post(()=>{
                if(view.OwnerTab!=opener || tabs.Count>=80)return;
                var tab=Add(url);
                if(tab!=null)tab.Opener=new WeakReference<Tab>(opener);
            });
        }
        sealed class Windows : LifeSpanHandler {
            readonly Browser app;readonly PageView view;
            public Windows(Browser b,PageView v){app=b;view=v;}
            protected override bool OnBeforePopup(IWebBrowser wb,IBrowser browser,IFrame frame,string url,string name,WindowOpenDisposition disposition,bool gesture,IPopupFeatures features,IWindowInfo info,IBrowserSettings settings,ref bool noJs,out IWebBrowser newBrowser){
                newBrowser=null;app.OpenLink(view,url,gesture);return true;
            }
            protected override bool DoClose(IWebBrowser wb,IBrowser browser){
                app.Post(()=>{var tab=view.OwnerTab;if(tab!=null)app.Close(tab);});
                return false;
            }
        }
        sealed class Requests : RequestHandler {
            readonly Browser app; readonly PageView view;
            public Requests(Browser b,PageView v){app=b;view=v;}
            protected override bool OnBeforeBrowse(IWebBrowser wb,IBrowser browser,IFrame frame,IRequest request,bool gesture,bool redirect){
                if(!frame.IsMain)return false;
                var url=request.Url;
                if(url=="about:blank" && !gesture && !redirect)return false;
                if(!Profile.Web(url))return true;
                app.Post(()=>{
                    var t=view.OwnerTab;
                    if(t==null || (!redirect && t.Requested!=null && new Uri(t.Requested)!=new Uri(url)))return;
                    t.Requested=null;t.Loading=true;t.FailedNavigation=false;t.Url=url;
                    app.RefreshTab(t);
                });
                return false;
            }
            protected override bool OnOpenUrlFromTab(IWebBrowser wb,IBrowser browser,IFrame frame,string url,WindowOpenDisposition disposition,bool gesture){
                app.OpenLink(view,url,gesture);return true;
            }
            protected override void OnRenderProcessTerminated(IWebBrowser wb,IBrowser browser,CefTerminationStatus status,int code,string message){
                app.Post(()=>{if(view.OwnerTab!=null)app.Fail(view.OwnerTab,"The CEF renderer stopped. Reload this tab to try again.");});
            }
        }
        sealed class Permissions : PermissionHandler {
            protected override bool OnRequestMediaAccessPermission(IWebBrowser wb,IBrowser browser,IFrame frame,string origin,MediaAccessPermissionType permissions,IMediaAccessCallback callback){
                using(callback)callback.Cancel();
                return true;
            }
            protected override bool OnShowPermissionPrompt(IWebBrowser wb,IBrowser browser,ulong id,string origin,PermissionRequestType permissions,IPermissionPromptCallback callback){
                using(callback)callback.Continue(PermissionRequestResult.Deny);
                return true;
            }
        }
        sealed class Display : DisplayHandler {
            readonly Browser app;readonly PageView view;
            public Display(Browser b,PageView v){app=b;view=v;}
            protected override void OnFullscreenModeChange(IWebBrowser wb,IBrowser browser,bool fullscreen){
                app.Post(()=>{if(view.OwnerTab!=null && app.current==view.OwnerTab)app.Fullscreen(fullscreen);});
            }
        }
        sealed class Files : DownloadHandler {
            readonly Browser app;
            public Files(Browser owner){app=owner;}
            protected override bool CanDownload(IWebBrowser wb,IBrowser b,string url,string method)=>Profile.Web(url);
            protected override bool OnBeforeDownload(IWebBrowser wb,IBrowser browser,DownloadItem item,IBeforeDownloadCallback callback){
                using(callback) {
                    if(!callback.IsDisposed && Profile.Web(item.Url))
                        callback.Continue(System.IO.Path.GetFileName(item.SuggestedFileName),true);
                }
                return true;
            }
            protected override void OnDownloadUpdated(IWebBrowser wb,IBrowser browser,DownloadItem item,IDownloadItemCallback callback){
                int id=item.Id;
                var name=System.IO.Path.GetFileName(item.FullPath);
                if(string.IsNullOrEmpty(name))name=item.SuggestedFileName;
                var state=item.IsComplete?"Completed":item.IsInProgress?"Downloading":"Interrupted";
                app.Post(()=>app.DownloadChanged(id,name,state));
                callback.Dispose();
            }
        }
    }
}
