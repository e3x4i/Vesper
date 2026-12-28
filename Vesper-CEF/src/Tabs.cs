using System;
using System.IO;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using CefSharp;
using LifeState=CefSharp.DevTools.Page.SetWebLifecycleStateState;
using static System.Windows.Visibility;

namespace Vesper {
    partial class Browser {
        sealed class Tab {
            public string Url, Title, Error, Draft="", Requested;
            public WeakReference<Tab> Opener;
            public Border Header;
            public DockPanel Box;
            public Button CloseButton;
            public TextBlock Caption;
            public ContentControl Icon;
            public PageView View;
            public DateTime LastActive;
            public bool Muted,Loading,Asleep,Suspending,FailedNavigation;
            public bool Ready=>View!=null && View.IsBrowserInitialized;
            public int Generation;
        }
        const int ClosedLimit=50;
        readonly List<Tab> tabs=new List<Tab>();
        readonly Stack<Link> closed=new Stack<Link>();
        Tab current;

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
            else if(!t.Loading && t.Error==null && t.Ready && !t.Muted && !t.Asleep){
                string host=new Uri(t.Url).Host;
                if(!Equals(t.Icon.Tag,host)){
                    t.Icon.Content=Brand(host);t.Icon.Tag=host;
                }
            } else {
                t.Icon.Tag=null;
                var g=SetGlyph(t.Icon,t.Error!=null?"\uE7BA":t.Loading?"\uE895":!t.Ready||t.Asleep?"\uE708":"\uE74F",14);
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
                Paint(old);
            }
            HideDrawer(true);
            if(t.View!=null) {
                t.View.Visibility=Visible;
                if(t.Asleep)Wake(t);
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
            t.View=null;t.Generation++;t.Muted=t.Asleep=t.Loading=t.Suspending=t.FailedNavigation=false;
            t.Requested=null;t.Icon.Tag=null;Release(v);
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
            if(current.Loading && (!current.Ready || !Profile.Web(current.View.Address))){Home();return;}
            if(!current.Ready){if(current.View==null)Navigate(current,current.Url);return;}
            if(current.Loading){current.Requested=null;current.View.Stop();current.Loading=false;Update();}
            else current.View.Reload();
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
            back.IsEnabled=t.View?.CanGoBack??false;
            forward.IsEnabled=t.View?.CanGoForward??false;
            SetGlyph(reload,t.Loading?"\uE711":"\uE72C");
            reload.ToolTip=t.Loading?"Stop":"Reload  Ctrl+R";
            bool saved=data.Favorites.Any(l=>l.Url==t.Url);
            SetGlyph(star,saved?"\uE735":"\uE734");
            star.IsEnabled=t.Url!="";
            star.Foreground=saved?iconInk:Muted;
            star.ToolTip=saved?"Remove bookmark":"Bookmark this page  Ctrl+D";
            if(homeChanged || (force && t.Url==""))Animate();
        }
        void RefreshTab(Tab t) {
            if(t==current)Update();else Paint(t);
        }
        async void Navigate(Tab t,string url){
            if(!Profile.Web(url) || closing || !tabs.Contains(t))return;
            int generation=++t.Generation;
            t.Requested=t.Url=url;t.Title=new Uri(url).Host;t.Error=null;t.Loading=true;t.FailedNavigation=false;
            t.Draft="";t.Icon.Tag=null;
            if(t==current){query.Clear();HideDrawer(true);Update(true);}
            Changed();
            try {
                if(t.View==null) {
                    t.View=TakeStandby()??CreateView(false);
                    t.View.OwnerTab=t;
                }
                var view=t.View;
                view.Visibility=t==current?Visible:Collapsed;
                if(!view.IsBrowserInitialized) {
                    var ready=view.Ready.Task;
                    if(await Task.WhenAny(ready,Task.Delay(16000))!=ready)throw new TimeoutException();
                    await ready;
                }
                if(closing || t.View!=view || t.Generation!=generation)return;
                if(t.Asleep)Wake(t);
                view.LoadUrl(url);
                if(t==current && !preferences && !drawerOpen && !address.IsKeyboardFocusWithin)view.Focus();
            } catch(Exception e){if(!closing && t.Generation==generation)Fail(t,WebError(e));}
        }
        void Fail(Tab t,string error) {
            DisposeView(t);t.Error=error;RefreshTab(t);
        }
        void Wire(PageView v){
            v.TitleChanged+=(s,e)=>Post(()=>{
                var t=v.OwnerTab;
                if(t==null || t.Requested!=null || !Profile.Web(v.Address) || string.IsNullOrWhiteSpace(v.Title))return;
                t.Title=v.Title.Substring(0,Math.Min(v.Title.Length,200));
                Paint(t);Changed();
            });
            v.AddressChanged+=(s,e)=>Post(()=>{
                var t=v.OwnerTab;
                if(t==null || t.Requested!=null || !Profile.Web(v.Address))return;
                t.Url=v.Address;RefreshTab(t);Changed();
            });
            v.LoadError+=(s,e)=>{
                if(e.ErrorCode==CefErrorCode.Aborted || !e.Frame.IsMain)return;
                string failed=e.FailedUrl,reason=e.ErrorCode.ToString();
                Post(()=>{
                    var t=v.OwnerTab;
                    if(t!=null && t.Url==failed)Fail(t,"Page load failed ("+reason+").");
                });
            };
            v.LoadingStateChanged+=(s,e)=>{
                if(e.IsLoading)return;
                string committed;
                using(var frame=e.Browser.MainFrame)committed=frame.Url;
                if(!Profile.Web(committed))return;
                Post(()=>{
                    var t=v.OwnerTab;
                    if(t==null || t.Requested!=null || new Uri(committed)!=new Uri(t.Url))return;
                    t.Url=committed;t.Loading=false;
                    t.Title=string.IsNullOrWhiteSpace(v.Title)?new Uri(t.Url).Host:v.Title.Substring(0,Math.Min(200,v.Title.Length));
                    data.History.RemoveAll(l=>l.Url==t.Url);
                    data.History.Insert(0,new Link(t.Title,t.Url));
                    if(data.History.Count>300)data.History.RemoveAt(300);
                    RefreshTab(t);Changed();
                });
            };
        }
        static async Task<bool> ChangeSleep(PageView v,bool freeze){
            using(var client=v.GetDevToolsClient()){
                var result=await client.Page.SetWebLifecycleStateAsync(freeze?LifeState.Frozen:LifeState.Active);
                return result.Success;
            }
        }
        async void Wake(Tab t){
            var view=t.View;
            try{
                if(await ChangeSleep(view,false) && t.View==view){t.Asleep=false;Paint(t);}
            }catch(Exception){if(t.View==view)Fail(t,"Unable to resume this page.");}
        }
        bool CanSleep(Tab t)=>!closing && data.SleepMinutes>0 && t!=current && !t.Loading && t.Ready &&
            (DateTime.UtcNow-t.LastActive).TotalMinutes>=data.SleepMinutes;
        async void SleepTabs(){
            foreach(var t in tabs.ToArray()){
                if(t.Suspending || t.Asleep || !CanSleep(t))continue;
                var v=t.View;t.Suspending=true;
                try{
                    var media=await v.EvaluateScriptAsync("window.frames.length>0 || Array.from(document.querySelectorAll('video,audio')).some(el=>!el.paused && !el.ended)",TimeSpan.FromSeconds(2));
                    if(t.View!=v || !CanSleep(t) || !media.Success || !Equals(media.Result,false))continue;
                    if(await ChangeSleep(v,true) && t.View==v){
                        t.Asleep=true;
                        if(!CanSleep(t))Wake(t);else Paint(t);
                    }
                }catch(Exception){/* Leave the current document intact if freezing is unsupported. */}
                finally{if(t.View==v)t.Suspending=false;}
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
            Action hardReload=()=>{if(current.Ready)current.View.Reload(true);};
            void Zoom(int step) {
                if(current.Ready)current.View.ZoomLevel=step==0?0:Math.Max(-7,Math.Min(8,current.View.ZoomLevel+step*.5));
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
                if(key==Key.Left && back.IsEnabled)a=()=>current.View?.Back();
                if(key==Key.Right && forward.IsEnabled)a=()=>current.View?.Forward();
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

