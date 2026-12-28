using System;
using System.IO;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.Wpf;
using static System.Windows.Visibility;

namespace Vesper {
    partial class Browser {
        sealed class Tab {
            public string Url, Title, Error, Draft="", Requested;
            public WeakReference<Tab> Opener;
            public ulong? NavigationId;
            public HashSet<string> MediaRequests;
            public Border Header;
            public DockPanel Box;
            public Button CloseButton;
            public TextBlock Caption;
            public ContentControl Icon;
            public Image Favicon;
            public int IconVersion;
            public WebView2 View;
            public CoreWebView2 Core;
            public DateTime LastActive;
            public bool Loading, Suspending, FailedNavigation;
            public bool Capture=>MediaRequests!=null;
        }
        const int ClosedLimit=50;
        readonly List<Tab> tabs=new List<Tab>();
        readonly Stack<Link> closed=new Stack<Link>();
        Tab current;
        Task<CoreWebView2Environment> environment;
        bool full;
        WindowState beforeFull;

        Tab Add(string url="",bool activate=true,string title=null) {
            if (tabs.Count>=80) { MessageBox.Show("You have 80 tabs open. Close one to open another.","Vesper");return null; }
            // A saved blank tab may still have a title from a previous interface language.
            var t=new Tab { Url=url, Title=url=="" ? "New tab" : title??new Uri(url).Host };
            tabs.Add(t);
            var box=t.Box=new DockPanel();
            t.Icon=new ContentControl { Width=20, Height=18, VerticalAlignment=VerticalAlignment.Center, HorizontalContentAlignment=HorizontalAlignment.Center, VerticalContentAlignment=VerticalAlignment.Center,
                ContentTemplate=(DataTemplate)win.Resources["FitIcon"] };
            box.Children.Add(t.Icon);
            var close=t.CloseButton=Btn(Glyph("\uE711",11),"Close tab  Ctrl+W",()=>Close(t),24,24);
            close.Foreground=Muted;
            DockPanel.SetDock(close,Dock.Right); box.Children.Add(close);
            t.Caption=Label(t.Title,13);
            t.Caption.Margin=new Thickness(7,0,3,0); box.Children.Add(t.Caption);
            t.Header=new Border { CornerRadius=new CornerRadius(10), Margin=new Thickness(1,0,1,0), Child=box,
                Height=33, BorderThickness=new Thickness(0,0,0,2), ClipToBounds=true, Cursor=Cursors.Hand };
            t.Header.MouseLeftButtonDown+=(s,e)=>{ e.Handled=true; Select(t); };
            t.Header.MouseDown+=(s,e)=> {
                if(e.ChangedButton==MouseButton.Middle){e.Handled=true; Close(t);}
                if(e.ChangedButton==MouseButton.Right){e.Handled=true;TabMenu(t);}
            };
            t.Header.MouseEnter+=(s,e)=>TabColor(t);
            t.Header.MouseLeave+=(s,e)=>TabColor(t);
            Row("Strip").Children.Add(t.Header);
            Paint(t);FitTabs();
            if (activate) {
                Select(t);
                if(Transitions && tabs.Count>1) {
                    if(t.Header.Width>=94)t.Header.BeginAnimation(FrameworkElement.WidthProperty,Ease(34,t.Header.Width,205));
                    Reveal(t.Header,0,5,180);
                }
            }
            Changed();
            return t;
        }
        void FitTabs() {
            var area=Get<DockPanel>("TabArea");
            if(tabs.Count==0 || area.ActualWidth<=0)return;
            double space=Math.Max(1,area.ActualWidth-43);
            var scroll=Get<ScrollViewer>("TabScroll");
            scroll.MaxWidth=space;
            if(scroll.HorizontalOffset!=0)scroll.ScrollToLeftEnd();
            // Divide physical pixels, so rounding at 125/150% DPI cannot push
            // the last tab offscreen. Keep the plus button outside this budget.
            double dpi=VisualTreeHelper.GetDpi(area).DpiScaleX;
            double slot=Math.Min(220*dpi,Math.Floor(space*dpi)/tabs.Count);
            bool compact=slot<82*dpi;
            for(int i=0;i<tabs.Count;i++) {
                var t=tabs[i];
                double width=(Math.Floor(slot*(i+1))-Math.Floor(slot*i))/dpi;
                double margin=width<32?0:Math.Round(dpi)/dpi;
                if(t.Header.HasAnimatedProperties)t.Header.BeginAnimation(FrameworkElement.WidthProperty,null);
                t.Header.Margin=new Thickness(margin,0,margin,0);
                t.Header.Width=Math.Max(1,width-2*margin);
                t.Header.Padding=compact?new Thickness(0):new Thickness(8,0,4,0);
                t.Box.HorizontalAlignment=compact?HorizontalAlignment.Center:HorizontalAlignment.Stretch;
                t.Caption.Visibility=compact?Collapsed:Visible;
                t.CloseButton.Visibility=width<104?Collapsed:Visible;
                t.Icon.Width=Math.Max(1,Math.Min(20,t.Header.Width-2));
            }
        }
        void Paint(Tab t) {
            TabColor(t);
            t.Header.ToolTip=t.Title;
            t.Caption.Text=t.Title;
            t.Caption.Foreground=t==current?TextInk:Muted;
            if(t.Url=="") {
                if(t.Icon.Content is System.Windows.Shapes.Path moon)moon.Fill=(Brush)win.Resources["Sunset"];
                else t.Icon.Content=Moon(16);
            }
            else if(t.Favicon!=null && !t.Loading && t.Error==null && t.Core!=null &&
                    !t.Core.IsMuted && !t.Core.IsDocumentPlayingAudio) {
                t.Icon.Content=t.Favicon;
                t.Favicon.Opacity=t.Core.IsSuspended ? .6 : 1;
            } else {
                var g=SetGlyph(t.Icon,t.Error!=null?"\uE7BA":t.Loading?"\uE895":t.Core==null||t.Core.IsSuspended?"\uE708":
                    t.Core.IsMuted?"\uE74F":t.Core.IsDocumentPlayingAudio?"\uE767":"\uE774",14);
                g.Foreground=t==current?iconInk:Muted;
            }
        }
        static TextBlock SetGlyph(ContentControl target,string symbol,int size=16) {
            if(target.Content is TextBlock text) { text.Text=symbol;return text; }
            var glyph=Glyph(symbol,size);
            target.Content=glyph;
            return glyph;
        }
        void Select(Tab t) {
            if(!tabs.Contains(t)) return;
            HidePreferences();
            if (full && t!=current) Fullscreen(false);
            var old=current;
            if(old?.Url=="")old.Draft=query.Text;
            current=t;
            if(old!=null && old!=t) {
                old.LastActive=DateTime.UtcNow;
                if(old.View!=null) old.View.Visibility=Collapsed;
                if(old.Core!=null && !old.Loading && !old.Capture && !old.Core.IsDocumentPlayingAudio)
                    old.Core.MemoryUsageTargetLevel=CoreWebView2MemoryUsageTargetLevel.Low;
                Paint(old);
            }
            HideDrawer(true);
            if(t.View!=null) {
                t.View.Visibility=Visible;
                if(t.Core!=null) {
                    if(t.Core.IsSuspended)t.Core.Resume();
                    else if(t.Core.MemoryUsageTargetLevel!=CoreWebView2MemoryUsageTargetLevel.Normal)
                        t.Core.MemoryUsageTargetLevel=CoreWebView2MemoryUsageTargetLevel.Normal;
                }
            }
            if(t.Url!="" && t.View==null && t.Error==null) Navigate(t,t.Url);
            else Update(true);
            WarmSoon();
            if(t.Url=="" && old?.Url!="")Reveal(Row("Hero"),0,10,225);
            if(old!=t) {
                query.Text=t.Draft;
                query.CaretIndex=query.Text.Length;
            }
            win.Dispatcher.BeginInvoke(new Action(()=>{
                if (t!=current || closing) return;
                t.Header.BringIntoView();
                if (t.Url=="") query.Focus(); else t.View?.Focus();
            }));
            Changed();
        }
        void Close(Tab t) {
            int i=tabs.IndexOf(t);
            if (i<0) return;
            if (full && t==current) Fullscreen(false);
            if(t.Url!="") {
                if(closed.Count>=ClosedLimit) {
                    var recent=closed.Take(ClosedLimit-1).Reverse().ToArray();
                    closed.Clear();
                    foreach(var item in recent)closed.Push(item);
                }
                closed.Push(new Link(t.Title,t.Url));
            }
            tabs.Remove(t);
            if(t.Header.Width<217)Row("Strip").Children.Remove(t.Header);
            else RemoveHeader(t.Header);
            DisposeView(t);
            if(t==current) {
                current=null;
                if(tabs.Count==0) Add();
                else if(t.Opener!=null && t.Opener.TryGetTarget(out var parent) && tabs.Contains(parent))Select(parent);
                else Select(tabs[Math.Min(i,tabs.Count-1)]);
            }
            FitTabs();Changed();
        }
        void DisposeView(Tab t) {
            var v=t.View;
            t.Core=null;t.View=null;t.Loading=false;t.MediaRequests=null;t.Suspending=false;t.FailedNavigation=false;
            t.NavigationId=null;t.Requested=null;
            t.IconVersion++;t.Favicon=null;
            if(v!=null) { Get<Grid>("Views").Children.Remove(v); v.Dispose(); }
        }
        void Home() {
            if(full) Fullscreen(false);
            DisposeView(current);
            current.Url="";current.Title="New tab";current.Error=null;
            query.Clear();
            Select(current);
        }
        void Refresh() {
            if(current.Url=="") { query.Focus();return; }
            if(current.Loading && (current.Core==null || !Profile.Web(current.Core.Source))) {
                // Detaching the controller invalidates its pending Initialize continuation.
                Home();
                return;
            }
            if(current.Core==null) { if(current.View==null) Navigate(current,current.Url);return; }
            if(current.Loading) {
                current.Requested=null;
                current.Core.Stop();
            } else current.Core.Reload();
        }
        void Update(bool force=false) {
            var t=current;
            if(t==null || closing) return;
            Paint(t);
            var home=Get<Grid>("Home");
            bool homeChanged=(home.Visibility==Visible)!=(t.Url=="");
            if(t.Url=="")EnsureWall();
            home.Visibility=t.Url==""?Visible:Collapsed;
            Get<Border>("Busy").Visibility=t.Loading?Visible:Collapsed;
            var error=Row("Failure");
            error.Visibility=t.Error!=null?Visible:Collapsed;
            if(t.Error!=null) {
                error.Children.Clear();
                error.Children.Add(Label("Couldn’t open this tab",22));
                error.Children.Add(new TextBlock {Text=t.Error,TextWrapping=TextWrapping.Wrap,Margin=new Thickness(0,14,0,16),Foreground=Muted});
                error.Children.Add(Btn("Try again",null,Refresh,160,42));
            }
            if((force || !address.IsKeyboardFocusWithin) && address.Text!=t.Url) { address.Text=t.Url; address.ScrollToHome(); }
            Get<TextBlock>("Status").Text=t.Url==""?"\uE721":t.Loading?"\uE774":
                t.Url.StartsWith("https:",StringComparison.OrdinalIgnoreCase) && t.Error==null && !t.FailedNavigation?"\uE72E":"\uE7BA";
            back.IsEnabled=t.Core?.CanGoBack??false;
            forward.IsEnabled=t.Core?.CanGoForward??false;
            SetGlyph(reload,t.Loading?"\uE711":"\uE72C");
            reload.ToolTip=t.Loading?"Stop":"Reload  Ctrl+R";
            bool saved=data.Favorites.Any(l=>l.Url==t.Url);
            SetGlyph(star,saved?"\uE735":"\uE734");
            star.IsEnabled=t.Url!="";
            star.Foreground=saved?iconInk:Muted;
            star.ToolTip=saved?"Remove bookmark":"Bookmark this page  Ctrl+D";
            if(homeChanged || (force && t.Url==""))Animate();
        }
        async void Navigate(Tab t,string url) {
            if(!Profile.Web(url) || closing || !tabs.Contains(t)) return;
            t.NavigationId=null;
            t.Requested=t.Url=url;t.Title=new Uri(url).Host;t.Error=null;t.Loading=true;t.FailedNavigation=false;
            t.Draft="";
            if(t==current)query.Clear();
            if(t==current) { HideDrawer(true); Update(true); }
            Changed();
            if(t.Core!=null) {
                t.Core.Navigate(url);
                if (t==current) t.View.Focus();
                return;
            }
            if(t.View!=null) return;
            var ready=standbyReady;
            var view=t.View=TakeStandby()??CreateView(false);
            view.Visibility=t==current?Visible:Collapsed;
            try {
                await (ready??Initialize(view));
                if(closing || t.View!=view || t.Requested==null)return;
                t.Core=view.CoreWebView2;
                Wire(t,view,t.Core);
                t.Core.Navigate(t.Requested);
                if(t==current && !preferences && !drawerOpen && !address.IsKeyboardFocusWithin) view.Focus();
            } catch(Exception e) {
                if(t.View==view) Fail(t,WebError(e));
            }
        }
        void Fail(Tab t,string error) {
            DisposeView(t); t.Error=error;
            if (current==t) Update();else Paint(t);
        }
        static string MediaKey(CoreWebView2PermissionKind kind,string uri) {
            if(kind!=CoreWebView2PermissionKind.Camera && kind!=CoreWebView2PermissionKind.Microphone)return null;
            if(!Profile.Web(uri))return null;
            return (int)kind+":"+new Uri(uri).GetLeftPart(UriPartial.Authority);
        }
        static void SetTitle(Tab t,string title) {
            t.Title=string.IsNullOrWhiteSpace(title)?new Uri(t.Url).Host:title.Substring(0,Math.Min(200,title.Length));
        }
        async void ReadFavicon(Tab t,CoreWebView2 core) {
            if(t.Core!=core || closing)return;
            int version=++t.IconVersion;
            try {
                using(var stream=await core.GetFaviconAsync(CoreWebView2FaviconImageFormat.Png)) {
                    if(t.Core!=core || version!=t.IconVersion || closing || stream==null)return;
                    if(stream.CanSeek)stream.Position=0;
                    var bytes=new MemoryStream();
                    stream.CopyTo(bytes);
                    if(bytes.Length==0){bytes.Dispose();return;}
                    bytes.Position=0;
                    var source=Decode(bytes,32);
                    t.Favicon=new Image {Source=source,Width=16,Height=16};
                    Paint(t);
                }
            } catch(Exception) { /* A missing or invalid site icon keeps the built-in glyph. */ }
        }
        void Wire(Tab t,WebView2 view,CoreWebView2 core) {
            core.FaviconChanged+=(s,e)=>ReadFavicon(t,core);
            core.PermissionRequested+=(s,e)=>{
                if(t.View!=view || (e.PermissionKind!=CoreWebView2PermissionKind.Microphone &&
                    e.PermissionKind!=CoreWebView2PermissionKind.Camera))return;
                if(t.MediaRequests==null)t.MediaRequests=new HashSet<string>();
                t.MediaRequests.Add(MediaKey(e.PermissionKind,e.Uri));
            };
            core.NavigationStarting+=(s,e)=>{
                if(t.View!=view || !Profile.Web(e.Uri)){e.Cancel=true;return;}
                if(e.IsRedirected && t.NavigationId!=e.NavigationId)return;
                t.NavigationId=e.NavigationId;
                if(e.IsRedirected || t.Requested==null || new Uri(t.Requested)==new Uri(e.Uri)) {
                    t.Requested=null;
                    t.Url=e.Uri;
                }
                t.Loading=true;t.FailedNavigation=false;
                if(current==t)Update();else Paint(t);
            };
            core.ContentLoading+=(s,e)=>{
                // Only a committed new document ends previous camera/microphone use.
                if(t.View!=view || t.NavigationId!=e.NavigationId)return;
                t.MediaRequests=null;
                t.IconVersion++;t.Favicon=null;
                string source=core.Source;
                if(t.Requested==null && source!=t.Url && Profile.Web(source)) {
                    t.Url=source;
                    if(current==t)Update();
                }
            };
            core.SourceChanged+=(s,e)=>{
                if(t.View!=view || !Profile.Web(core.Source)) return;
                if(t.Loading && (e.IsNewDocument || t.Requested==null ||
                    new Uri(t.Requested).AbsoluteUri!=new Uri(core.Source).AbsoluteUri))return;
                if(!e.IsNewDocument && t.Requested!=null) {
                    // A fragment jump need not raise a NavigationStarting/Completed pair.
                    t.Requested=null;t.Loading=false;
                }
                t.Url=core.Source;
                if(current==t)Update(true);
                Changed();
            };
            core.DocumentTitleChanged+=(s,e)=>{
                if (t.View!=view || t.Loading || !Profile.Web(t.Url))return;
                SetTitle(t,core.DocumentTitle);
                Paint(t);
                Changed();
            };
            core.HistoryChanged+=(s,e)=>{if (t.View==view && current==t) Update();};
            core.NavigationCompleted+=(s,e)=>{
                if (t.View!=view || t.NavigationId!=e.NavigationId)return;
                if (t.Requested!=null && e.WebErrorStatus==CoreWebView2WebErrorStatus.OperationCanceled)return;
                t.Requested=null;t.NavigationId=null;
                t.Loading=false;
                string source=core.Source;
                bool web=Profile.Web(source);
                t.FailedNavigation=!e.IsSuccess && (!web || e.WebErrorStatus!=CoreWebView2WebErrorStatus.OperationCanceled);
                if(web) {
                    t.Url=source;
                    SetTitle(t,core.DocumentTitle);
                }
                if(e.IsSuccess && web){
                    if(t.Favicon==null && !string.IsNullOrEmpty(core.FaviconUri))ReadFavicon(t,core);
                    data.History.RemoveAll(l=>l.Url==t.Url);
                    data.History.Insert(0,new Link(t.Title,t.Url));
                    if(data.History.Count>300)data.History.RemoveAt(300);
                    Changed();
                }
                if(current==t)Update();
                else {
                    if(!t.Capture && !core.IsDocumentPlayingAudio)
                        core.MemoryUsageTargetLevel=CoreWebView2MemoryUsageTargetLevel.Low;
                    Paint(t);
                }
            };
            core.IsDocumentPlayingAudioChanged+=(s,e)=>{if(t.View==view)Paint(t);};
            core.NewWindowRequested+=OpenPopup;
            core.WindowCloseRequested+=(s,e)=>{
                pendingWindowClose?.Abort();
                pendingWindowClose=null;
                win.Dispatcher.BeginInvoke(new Action(()=>{if(!closing && t.View==view)Close(t);}));
            };
            core.ContainsFullScreenElementChanged+=(s,e)=>{
                if(t.View==view && t==current)Fullscreen(core.ContainsFullScreenElement);
            };
            core.ProcessFailed+=(s,e)=>{
                bool crashed=e.ProcessFailedKind==CoreWebView2ProcessFailedKind.BrowserProcessExited;
                if(crashed)environment=null;
                if(crashed || e.ProcessFailedKind==CoreWebView2ProcessFailedKind.RenderProcessExited)
                    win.Dispatcher.BeginInvoke(new Action(()=>{if(t.View==view)Fail(t,"The WebView2 process stopped.");}));
            };
        }
        bool CanSleep(Tab t) => !closing && data.SleepMinutes>0 && t!=current && !t.Loading &&
            (DateTime.UtcNow-t.LastActive).TotalMinutes>=data.SleepMinutes;
        async void SleepTabs() {
            if(closing || data.SleepMinutes<=0)return;
            HashSet<string> denied=null,allowed=null;
            foreach(var t in tabs.ToArray()) {
                var c=t.Core;
                if(c==null || t.Suspending || !CanSleep(t))continue;
                try {
                    if(c.IsSuspended || c.IsDocumentPlayingAudio)continue;
                    t.Suspending=true;
                    // A request is not a grant. Read native decisions once per pass.
                    // If the choice is pending or ambiguous, keep calls running.
                    if(denied==null) {
                        var permissions=await c.Profile.GetNonDefaultPermissionSettingsAsync();
                        if(t.Core!=c || !CanSleep(t) || c.IsDocumentPlayingAudio)continue;
                        denied=new HashSet<string>();allowed=new HashSet<string>();
                        foreach(var p in permissions) {
                            string key=MediaKey(p.PermissionKind,p.PermissionOrigin);
                            if(key==null)continue;
                            if(p.PermissionState==CoreWebView2PermissionState.Deny)denied.Add(key);
                            if(p.PermissionState==CoreWebView2PermissionState.Allow)allowed.Add(key);
                        }
                    }
                    if(t.Capture) {
                        t.MediaRequests.ExceptWith(denied);
                        if(t.MediaRequests.Count>0)continue;
                        t.MediaRequests=null;
                    }
                    // A remembered grant can bypass PermissionRequested entirely.
                    if(allowed.Count>0 && (allowed.Contains(MediaKey(CoreWebView2PermissionKind.Camera,t.Url)) ||
                        allowed.Contains(MediaKey(CoreWebView2PermissionKind.Microphone,t.Url))))continue;
                    // Suspension owns its memory target. Reapplying Low here cannot
                    // release pages touched by the renderer during suspension.
                    await c.TrySuspendAsync();
                    if(t.Core!=c || closing)continue;
                    if(!CanSleep(t) || t.Capture || c.IsDocumentPlayingAudio) {
                        if(c.IsSuspended)c.Resume();
                    }
                    Paint(t);
                } catch (InvalidOperationException) { }
                  catch (System.Runtime.InteropServices.COMException) { }
                  catch (NotImplementedException) { }
                finally {if(t.Core==c)t.Suspending=false;}
            }
        }
        void Fullscreen(bool enabled) {
            if (full==enabled)return;
            full=enabled;Dismiss();
            Row("Chrome").Visibility=full?Collapsed:Visible;
            if(full) {
                beforeFull=win.WindowState;
                win.ResizeMode=ResizeMode.NoResize;
                win.WindowState=WindowState.Maximized;
                Get<Grid>("Root").Margin=new Thickness(0);
            } else {
                win.ResizeMode=ResizeMode.CanResize;
                win.WindowState=beforeFull;
                Get<Grid>("Root").Margin=new Thickness(beforeFull==WindowState.Maximized?8:0);
            }
        }
        void KeyPressed(object sender,KeyEventArgs e) {
            if(current==null || e.Handled)return;
            var mod=Keyboard.Modifiers;
            var key=e.Key==Key.System?e.SystemKey:e.Key;
            if(preferences){
                if(key==Key.Escape || (mod==ModifierKeys.Control && key==Key.OemComma)){
                    e.Handled=true;HidePreferences();
                }
                return;
            }
            Action addressFocus=()=>{ Fullscreen(false);HideDrawer(true);address.Focus();address.SelectAll(); };
            Action next=()=>Select(tabs[(tabs.IndexOf(current)+1)%tabs.Count]);
            Action prev=()=>Select(tabs[(tabs.IndexOf(current)-1+tabs.Count)%tabs.Count]);
            Action hardReload=()=>{if(current.Core!=null)_=current.Core.CallDevToolsProtocolMethodAsync("Page.reload","{\"ignoreCache\":true}");};
            void Zoom(int step) {
                if(current.View!=null)current.View.ZoomFactor=step==0?1:Math.Max(.25,Math.Min(5,current.View.ZoomFactor+step*.1));
            }
            Action a=null;
            if(mod==ModifierKeys.Control) {
                switch(key) {
                    case Key.E:case Key.K:case Key.L:a=addressFocus;break;
                    case Key.OemComma:a=Settings;break;
                    case Key.F4:
                    case Key.W:a=()=>Close(current);break;
                    case Key.PageUp:a=prev;break;
                    case Key.PageDown:case Key.Tab:a=next;break;
                    case Key.Add:case Key.OemPlus:a=()=>Zoom(1);break;
                    case Key.Subtract:case Key.OemMinus:a=()=>Zoom(-1);break;
                    case Key.D0:case Key.NumPad0:a=()=>Zoom(0);break;
                    case Key.F5:a=hardReload;break;
                    case Key.T:a=()=>Add();break;
                    case Key.R:a=Refresh;break;
                    case Key.H:a=()=>Library(true);break;
                    case Key.D:a=Bookmark;break;
                    case Key.J:a=Downloads;break;
                }
                if(key>=Key.D1 && key<=Key.D9) {
                    int n=key==Key.D9?tabs.Count-1:key-Key.D1;
                    if(n<tabs.Count)a=()=>Select(tabs[n]);
                }
            } else if(mod==(ModifierKeys.Control|ModifierKeys.Shift)) {
                if(key==Key.Tab)a=prev;
                if(key==Key.R)a=hardReload;
                if(key==Key.OemPlus)a=()=>Zoom(1);
                if(key==Key.O)a=()=>Library(false);
                if(key==Key.T && closed.Count>0)a=()=>{ if(tabs.Count<80)Add(closed.Pop().Url); };
            } else if(mod==ModifierKeys.Alt) {
                if(key==Key.Left && back.IsEnabled)a=()=>current.Core?.GoBack();
                if(key==Key.Right && forward.IsEnabled)a=()=>current.Core?.GoForward();
                if(key==Key.Home)a=Home;
                if(key==Key.D)a=addressFocus;
            } else if(mod==ModifierKeys.None) {
                if(key==Key.F5)a=Refresh;
                if(key==Key.F6)a=addressFocus;
                if(key==Key.F11)a=()=>Fullscreen(!full);
                if(key==Key.Escape) {
                    if(full) a=()=>Fullscreen(false);
                    else if(Get<Border>("Drawer").IsVisible)a=Dismiss;
                    else if(address.IsKeyboardFocusWithin)a=()=>{address.Text=current.Url;address.SelectAll();};
                    else if(current.Loading)a=Refresh;
                }
            }
            if(a!=null) { e.Handled=true;win.Dispatcher.BeginInvoke(a); }
        }
    }
}

