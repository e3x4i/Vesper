using System;
using System.IO;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;
using CefSharp;
using CefSharp.Wpf;

namespace Vesper {
    partial class Browser {
        sealed class PageView : ChromiumWebBrowser {
            public volatile Tab OwnerTab;
            public readonly TaskCompletionSource<bool> Ready=new TaskCompletionSource<bool>(TaskCreationOptions.RunContinuationsAsynchronously);
            public PageView():base("about:blank") {
                IsBrowserInitializedChanged+=(s,e)=>{if(IsBrowserInitialized)Ready.TrySetResult(true);};
            }
        }
        bool started;
        PageView standby;
        readonly DispatcherTimer warmTimer=new DispatcherTimer(DispatcherPriority.Background){Interval=TimeSpan.FromMilliseconds(1)};
        readonly DispatcherTimer standbyExpiry=new DispatcherTimer{Interval=TimeSpan.FromSeconds(45)};
        void StartEnvironment(){
            if(started)return;
            var root=Path.Combine(directory,"Chromium");
            Directory.CreateDirectory(root);
            var options=new CefSettings {
                Locale="en-US",RootCachePath=root,CachePath=Path.Combine(root,"Default"),
                PersistSessionCookies=false, LogSeverity=LogSeverity.Error,
                LogFile=Path.Combine(directory,"cef.log"),
                BrowserSubprocessPath=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"CefSharp.BrowserSubprocess.exe")
            };
            if(!Cef.Initialize(options))throw new InvalidOperationException("CEF initialization failed");
            started=true;
        }
        void Post(Action action){
            if(!win.Dispatcher.HasShutdownStarted)win.Dispatcher.BeginInvoke(new Action(()=>{if(!closing)action();}));
        }
        PageView CreateView(bool hidden){
            StartEnvironment();
            var v=new PageView {Visibility=hidden?Visibility.Hidden:Visibility.Visible};
            v.RequestHandler=new Requests(this,v);
            v.LifeSpanHandler=new Windows(this,v);
            v.DownloadHandler=new Files(this);
            v.PermissionHandler=new Permissions();
            v.DisplayHandler=new Display(this,v);
            Wire(v);
            Get<Grid>("Views").Children.Add(v);
            return v;
        }
        void Release(PageView v){
            if(v==null)return;
            v.OwnerTab=null;v.Ready.TrySetCanceled();
            Get<Grid>("Views").Children.Remove(v);v.Dispose();
        }
        PageView TakeStandby(){
            warmTimer.Stop();standbyExpiry.Stop();
            var v=standby;standby=null;return v;
        }
        void DiscardStandby()=>Release(TakeStandby());
        void WarmSoon(){
            if(data.LowMemory || closing || current?.Url!="" || win.WindowState==WindowState.Minimized){DiscardStandby();return;}
            if(standby!=null){standbyExpiry.Stop();standbyExpiry.Start();}
            else warmTimer.Start();
        }
        void Prepare(){
            warmTimer.Stop();
            if(data.LowMemory || closing || standby!=null || win.WindowState==WindowState.Minimized || (current!=null && current.Url!=""))return;
            try {standby=CreateView(true);standbyExpiry.Start();}
            catch(Exception){DiscardStandby();}
        }
        void InstallLifecycle(bool startHome){
            if(startHome && !data.LowMemory)win.SourceInitialized+=(s,e)=>Prepare();
            warmTimer.Tick+=(s,e)=>Prepare();
            standbyExpiry.Tick+=(s,e)=>DiscardStandby();
            win.Closed+=(s,e)=>{DiscardStandby();gif?.Dispose();};
        }
    }
}

