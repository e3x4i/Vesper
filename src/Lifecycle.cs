using System;
using System.IO;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;
using static System.Windows.Visibility;

namespace Vesper {
    partial class Browser {
        WebView2 standby;
        Task standbyReady;
        readonly DispatcherTimer warmTimer=new DispatcherTimer(DispatcherPriority.Background) {Interval=TimeSpan.FromMilliseconds(1)};
        readonly DispatcherTimer standbyExpiry=new DispatcherTimer {Interval=TimeSpan.FromSeconds(45)};
        WebView2 CreateView(bool hidden) {
            var v=new WebView2 {DefaultBackgroundColor=System.Drawing.Color.FromArgb(24,25,29),Visibility=hidden?Hidden:Visible};
            v.PreviewKeyDown+=KeyPressed;
            Get<Grid>("Views").Children.Add(v);
            return v;
        }
        Task<CoreWebView2Environment> GetEnvironment() {
            if(environment==null || environment.IsFaulted || environment.IsCanceled)
                environment=CoreWebView2Environment.CreateAsync(null,Path.Combine(directory,"WebView"),
                    new CoreWebView2EnvironmentOptions { Language=UiLanguage });
            return environment;
        }
        async void StartEnvironment() {
            if(data.LowMemory || closing)return;
            // Overlap WebView2 startup with construction of the native home page.
            // A failed speculative start is retried and surfaced on actual navigation.
            try { await GetEnvironment(); } catch(Exception) { }
        }
        async Task Initialize(WebView2 v) {
            var env=await GetEnvironment();
            if(closing || v.Parent==null)return;
            await v.EnsureCoreWebView2Async(env);
            if(closing || v.Parent==null)return;
            var core=v.CoreWebView2;
            var settings=core.Settings;
            settings.IsWebMessageEnabled=false;
            settings.AreHostObjectsAllowed=false;
            settings.IsPasswordAutosaveEnabled=false;
            var profile=core.Profile;
            if(profile.PreferredColorScheme!=ColorScheme)profile.PreferredColorScheme=ColorScheme;
            core.LaunchingExternalUriScheme+=(s,e)=>e.Cancel=true;
            TrackDownloads(core);
        }
        WebView2 TakeStandby() {
            warmTimer.Stop();
            standbyExpiry.Stop();
            var old=standby;
            standby=null;standbyReady=null;
            return old;
        }
        void DiscardStandby() {
            var old=TakeStandby();
            if(old==null)return;
            Get<Grid>("Views").Children.Remove(old);old.Dispose();
        }
        void WarmSoon() {
            if(data.LowMemory || closing || current?.Url!="" || win.WindowState==WindowState.Minimized) {
                DiscardStandby();
                return;
            }
            if(standby!=null) {
                standbyExpiry.Stop();
                standbyExpiry.Start();
                return;
            }
            warmTimer.Start();
        }
        void Prepare(object sender,EventArgs e) {
            warmTimer.Stop();
            if(data.LowMemory || closing || standby!=null || current?.Url!="" || win.WindowState==WindowState.Minimized)return;
            PrepareStandby();
        }
        async void PrepareStandby() {
            if(data.LowMemory || closing || standby!=null || win.WindowState==WindowState.Minimized)return;
            var v=standby=CreateView(true);
            standbyExpiry.Start();
            try {
                standbyReady=Initialize(v);
                await standbyReady;
                if(standby==v && !closing)
                    v.CoreWebView2.ProcessFailed+=(s,args)=>{if(standby==v)DiscardStandby();};
            } catch { if(standby==v)DiscardStandby(); }
        }
        void InstallLifecycle(bool startHome) {
            // Start the first blank controller as soon as the window has an HWND.
            if(startHome && !data.LowMemory)win.SourceInitialized+=(s,e)=>PrepareStandby();
            warmTimer.Tick+=Prepare;
            standbyExpiry.Tick+=(s,e)=>DiscardStandby();
            win.Closed+=(s,e)=>{DiscardStandby();gif?.Dispose();};
        }
    }
}

