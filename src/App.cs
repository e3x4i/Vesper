using System;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using System.Reflection;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Media.Animation;
using System.Windows.Markup;
using System.Windows.Threading;
using System.Globalization;
using Shape = System.Windows.Shapes.Path;
using static System.Windows.Visibility;

[assembly: AssemblyTitle("Vesper")]
[assembly: AssemblyVersion("0.4.1.0")]

namespace Vesper {
    partial class Browser {
        const string UiLanguage="en-US";
        static string ErrorCode(Exception e) => "Error 0x"+e.GetBaseException().HResult.ToString("X8");
        static string WebError(Exception e) => "WebView2 could not start this page. "+ErrorCode(e);
        static Stream Asset(string key) => Assembly.GetExecutingAssembly().GetManifestResourceStream(key);
        readonly Window win;
        readonly string directory, file;
        readonly Profile data;
        readonly DispatcherTimer saveTimer = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(600) };
        readonly DispatcherTimer maintenance = new DispatcherTimer { Interval = TimeSpan.FromSeconds(15) };
        readonly DispatcherTimer skyTimer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2.4) };
        readonly Random random = new Random();
        bool closing, confirmWindowClose;
        DispatcherOperation pendingWindowClose;
#if !CHECK
        bool saveError;
#endif
        Button engine, motion, back, forward, reload, star, maximize;
        TextBox address, query;
        T Get<T>(string key) where T:FrameworkElement => (T)win.FindName(key);
        StackPanel Row(string key) => Get<StackPanel>(key);
        static Brush Ink(string color) => (Brush)new BrushConverter().ConvertFromString(color);
        readonly SolidColorBrush Accent = new SolidColorBrush(), Muted = new SolidColorBrush(), Tile = new SolidColorBrush(), TextInk=new SolidColorBrush();
        static readonly FontFamily Symbol = new FontFamily("Segoe MDL2 Assets");
        static TextBlock Glyph(string symbol, int size = 16) => new TextBlock {
            Text = symbol, FontFamily = Symbol, FontSize = size, VerticalAlignment = VerticalAlignment.Center
        };
        Button Btn(object content, string tip, Action action, double width = 35, double height = 33) {
            var b = new Button { Content = content, ToolTip = tip, Width = width, Height = height,
                Padding = new Thickness(0), HorizontalContentAlignment = HorizontalAlignment.Center };
            b.Click += (s,e) => action();
            void Hover(double goal) {
                if(!(b.Template?.FindName("Highlight",b) is Border glow))return;
                double start=glow.Opacity;
                glow.Opacity=goal;
                glow.BeginAnimation(UIElement.OpacityProperty,Transitions?Ease(start,goal,155):null);
            }
            b.MouseEnter+=(s,e)=>Hover(1);
            b.MouseLeave+=(s,e)=>Hover(0);
            return b;
        }
        Button Tool(string parent, string icon, string tip, Action action, int width = 36) {
            Button b = Btn(Glyph(icon), tip, action, width);
            Row(parent).Children.Add(b);
            return b;
        }
        Shape Moon(double size) => new Shape { Data = (Geometry)win.Resources["Moon"],
            Fill = (Brush)win.Resources["Sunset"], Stretch = Stretch.Uniform, Width = size, Height = size };
        static TextBlock Label(string s, int size=14) => new TextBlock { Text = s, FontSize = size, VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis };

        [STAThread] static int Main() {
            var english=CultureInfo.GetCultureInfo(UiLanguage);
            CultureInfo.DefaultThreadCurrentUICulture=english;
            CultureInfo.CurrentUICulture=english;
            CultureInfo.DefaultThreadCurrentCulture=english;
            CultureInfo.CurrentCulture=english;
#if CHECK
            return Verify();
#else
            using (var mutex = new Mutex(true, @"Local\VesperBrowser01", out bool first)) {
                if (!first) {
                    MessageBox.Show("Vesper is already running. Press Alt+Tab to switch to its window.", "Vesper");
                    return 0;
                }
                try {
                    var app = new Application();
                    var b = new Browser(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "VesperBrowser"));
                    return app.Run(b.win);
                } catch(Exception ex) {
                    MessageBox.Show("Vesper could not start. "+ErrorCode(ex),"Vesper");
                    return 1;
                }
            }
#endif
        }
        Browser(string folder) {
            directory = folder;
            Directory.CreateDirectory(directory);
            file = Path.Combine(directory,"profile.json");
            data = Profile.Load(file);
            StartEnvironment();
            int selected=Math.Min(data.Tabs.Count-1,Math.Max(0,data.Selected));
            bool startHome=!data.Restore || selected<0 || data.Tabs[selected].Url=="";
            // The frozen built-in bitmap can be decoded alongside XAML loading.
            int wall=data.Wallpaper==1?1:0;
            var background=startHome && data.Wallpaper!=2 ? Task.Run(()=>BuiltIn(wall)) : null;
            using (var stream = Asset("Shell.xaml")) win = (Window)XamlReader.Load(stream);
            InstallLifecycle(startHome);
            win.Icon = BitmapFrame.Create(Asset("Vesper.ico"), BitmapCreateOptions.None, BitmapCacheOption.OnLoad);
            win.Width = Math.Min(win.Width, SystemParameters.WorkArea.Width*.94);
            win.Height = Math.Min(win.Height, SystemParameters.WorkArea.Height*.94);
            win.StateChanged += (s,e) => {
                bool max = win.WindowState == WindowState.Maximized;
                Get<Grid>("Root").Margin = new Thickness(max && !full ? 8 : 0);
                maximize.Content = Glyph(max ? "\uE923" : "\uE922", 12);
                Animate();WarmSoon();
            };
            win.Closing += OnClosing;
            win.Closed += (s,e)=>FinishSession();
            saveTimer.Tick += (s,e) => { saveTimer.Stop(); SaveInBackground(); };
            maintenance.Tick += (s,e) => { Clock(); SleepTabs(); };
            skyTimer.Tick += (s,e) => { Meteor();skyTimer.Interval=TimeSpan.FromSeconds(1.2+random.NextDouble()*2.1); };
            win.PreviewKeyDown += KeyPressed;
            address = Get<TextBox>("Address"); query = Get<TextBox>("Query");
            ConfigureBar(address,"Hint","Pill");
            ConfigureBar(query,"Placeholder","SearchBand");
            Row("Logo").Children.Add(Btn(Moon(23),"Vesper · Home", Home,49,34));
            Tool("Caption","\uE921","Minimize",()=>SystemCommands.MinimizeWindow(win),44).Content=Glyph("\uE921",12);
            maximize=Tool("Caption","\uE922","Maximize or restore",Maximize,44);
            maximize.Content = Glyph("\uE922",12);
            Tool("Caption","\uE8BB","Close",()=>SystemCommands.CloseWindow(win),45).Content=Glyph("\uE8BB",12);
            Get<DockPanel>("TitleBar").MouseLeftButtonDown += (s,e) => {
                if (e.ClickCount==2) Maximize();
                else if (e.LeftButton==MouseButtonState.Pressed) win.DragMove();
            };
            Get<DockPanel>("TabArea").SizeChanged += (s,e)=>FitTabs();
            Get<ScrollViewer>("TabScroll").PreviewMouseWheel += (s,e) => {
                var pane=(ScrollViewer)s; pane.ScrollToHorizontalOffset(pane.HorizontalOffset-e.Delta); e.Handled=true;
            };
            Tool("NewTab","\uE710","New tab  Ctrl+T",()=>Add());
            back=Tool("Nav","\uE72B","Back  Alt+←",()=>current.Core?.GoBack());
            forward=Tool("Nav","\uE72A","Forward  Alt+→",()=>current.Core?.GoForward());
            reload=Tool("Nav","\uE72C","Reload  Ctrl+R",Refresh);
            Tool("Nav","\uE80F","Home  Alt+Home",Home);
            star=Tool("StarSlot","\uE734","Bookmark this page  Ctrl+D",Bookmark);
            star.Height=30;
            Tool("Tools","\uE896","Downloads  Ctrl+J",Downloads);
            Tool("Tools","\uE728","Bookmarks  Ctrl+Shift+O",()=>Library(false));
            Tool("Tools","\uE81C","History  Ctrl+H",()=>Library(true));
            Tool("Tools","\uE713","Settings",Settings);
            Tool("Dismiss","\uE8BB","Close panel  Esc",Dismiss);
            var go=Tool("Submit","\uE72A","Go",()=>Submit(query),43);
            go.Height=43; go.Background=(Brush)win.Resources["Sunset"]; go.Foreground=Ink("#171321");
            engine=Btn(null,"Choose search engine",Providers,56,40);
            Row("Engines").Children.Add(engine);
            motion=Tool("BottomLeft","\uE769","Pause animations",ToggleMotion,39);
            motion.Background=Ink("#A0181B30"); motion.Height=38;
            var notes=Tool("BottomRight","\uE70F","Notes",Notes,40);
            notes.Height=38; notes.Background=motion.Background;
            var custom = new StackPanel { Orientation=Orientation.Horizontal };
            custom.Children.Add(Glyph("\uE9E9"));
            custom.Children.Add(new TextBlock{Text="Customize",Margin=new Thickness(9,0,0,0)});
            var settings=Btn(custom,"Appearance and settings",Settings,144,38);
            settings.Margin=new Thickness(8,0,0,0); settings.Background=motion.Background;
            Row("BottomRight").Children.Add(settings);
            InitMotion();
            InitPreferences();
            // A restored site does not need a decoded wallpaper or an animated GIF.
            if(background!=null)SetWall(wall,background.GetAwaiter().GetResult(),null);
            else if(startHome)LoadWall();
            else Get<Grid>("Home").Visibility=Collapsed;
            Get<Grid>("Stage").SizeChanged += (s,e) => Layout();
            Clock();
            win.Loaded += (s,e) => {
                if (data.Restore) foreach (var item in data.Tabs) Add(item.Url,false,item.Title);
                if (tabs.Count==0) Add();
                else Select(tabs[selected]);
                maintenance.Start(); Layout();WarmSoon();
            };
        }
        void OnClosing(object sender,System.ComponentModel.CancelEventArgs e) {
            // WebView2 WPF calls Window.Close synchronously *before* forwarding
            // WindowCloseRequested to us. Let that notification cancel the host
            // close, so a page can only close its own tab.
            if(!confirmWindowClose && tabs.Any(t=>t.Core!=null)) {
                e.Cancel=true;
                if(pendingWindowClose==null)
                    pendingWindowClose=win.Dispatcher.BeginInvoke(DispatcherPriority.Normal,new Action(()=>{
                        pendingWindowClose=null;
                        if(closing)return;
                        confirmWindowClose=true;
                        try { win.Close(); } finally { confirmWindowClose=false; }
                    }));
                return;
            }
            FinishSession();
        }
        void FinishSession() {
            if(closing)return;
            closing=true;
            saveTimer.Stop(); maintenance.Stop(); StopScene();
            Save();
            CancelPopups();
            foreach(var t in tabs)DisposeView(t);
        }
        void ConfigureBar(TextBox box,string hint,string border) {
            var band=Get<Border>(border);
            band.BorderBrush=line;
            box.TextChanged += (s,e) => {
                Get<TextBlock>(hint).Visibility = box.Text.Length==0 ? Visible : Collapsed;
                if(box.IsKeyboardFocusWithin && box.Text.Length>0 && current?.Url=="")WarmSoon();
            };
            box.GotKeyboardFocus += (s,e) => { band.BorderBrush=iconInk; box.SelectAll(); };
            box.LostKeyboardFocus += (s,e)=>{
                band.BorderBrush=line;
                if(box==address && current!=null) { address.Text=current.Url;address.ScrollToHome(); }
            };
            box.PreviewMouseLeftButtonDown += (s,e)=> { if(!box.IsKeyboardFocusWithin){box.Focus();e.Handled=true;} };
            box.KeyDown += (s,e)=> { if(e.Key==Key.Enter) { e.Handled=true; Submit(box); } };
        }
        void Submit(TextBox box) {
            string url=data.Resolve(box.Text);
            if (!Profile.Web(url)) { box.SelectAll(); return; }
            Keyboard.ClearFocus();
            Navigate(current,url);
        }
        void Maximize() {
            if (!full) win.WindowState=win.WindowState==WindowState.Maximized ? WindowState.Normal : WindowState.Maximized;
        }
        void Changed() { if (!closing) {saveTimer.Stop();saveTimer.Start();} }
        Task<Exception> pendingSave;
        void CaptureSession() {
            data.Tabs = data.Restore ? tabs.Select(t=>new Link(t.Title,t.Url)).ToList() : new System.Collections.Generic.List<Link>();
            data.Selected = data.Restore ? tabs.IndexOf(current) : 0;
        }
        Exception WriteProfile(Profile snapshot) {
            try { snapshot.Save(file); return null; }
            catch (Exception ex) { return ex; }
        }
        void Saved(Exception e) {
#if CHECK
            if(e!=null)throw new IOException("Saving profile failed",e);
#else
            if(e==null) { saveError=false; return; }
            if (!saveError) { saveError=true; MessageBox.Show("Couldn’t save your profile. Check disk space and write permissions. "+ErrorCode(e),"Vesper"); }
#endif
        }
        async void SaveInBackground() {
            if(closing)return;
            // Coalesce changes while a slow disk is still replacing profile.json.
            if(pendingSave!=null) { Changed(); return; }
            CaptureSession();
            var snapshot=data.Snapshot();
            var job=pendingSave=Task.Run(()=>WriteProfile(snapshot));
            var error=await job;
            if(pendingSave!=job)return;
            pendingSave=null;
            if(!closing)Saved(error);
        }
        void Save() {
            // The worker never waits for the dispatcher. The final write must win.
            saveTimer.Stop();
            pendingSave?.GetAwaiter().GetResult();
            pendingSave=null;
            CaptureSession();
            Saved(WriteProfile(data));
        }
        void EnsureWall() {
            if(Get<Image>("Sky").Source!=null)return;
            LoadWall();
            Layout();
        }
        void Layout() {
            var sky=Get<Image>("Sky");
            if(sky.Source==null)return;
            var stage=Get<Grid>("Stage");
            bool small=stage.ActualWidth<760;
            var cols=Get<Grid>("HeroGrid").ColumnDefinitions;
            bool right=data.Wallpaper==0;
            bool center=small || data.Wallpaper==2;
            cols[0].Width=new GridLength(center?1:right?41:59,GridUnitType.Star);
            cols[1].Width=new GridLength(center?0:right?59:41,GridUnitType.Star);
            Grid.SetColumn(Row("Hero"),right && !center?1:0);
            Row("ClockBox").HorizontalAlignment=right?HorizontalAlignment.Right:HorizontalAlignment.Left;
            Row("ClockBox").Margin=new Thickness(36,24,36,0);
            Get<TextBlock>("Clock").TextAlignment=right?TextAlignment.Right:TextAlignment.Left;
            sky.Opacity=small ? .55 : 1;
            // Anchor the focal point of the image across different window shapes.
            double ratio=sky.Source.Width/sky.Source.Height;
            sky.Width=Math.Max(stage.ActualWidth,stage.ActualHeight*ratio);
            sky.Height=sky.Width/ratio;
            Canvas.SetLeft(sky,-(center?.50:right?.20:.72)*(sky.Width-stage.ActualWidth));
            Canvas.SetTop(sky,-(right?.16:center?.5:.36)*(sky.Height-stage.ActualHeight));
            PositionPortrait(sky);
            Row("ClockBox").Visibility=data.ShowTime && stage.ActualHeight>480 ? Visible : Collapsed;
            var quick=Get<System.Windows.Controls.Primitives.UniformGrid>("Quick");
            var size=Math.Min(1,(Math.Min(638,stage.ActualWidth*(small?1:.59)-60))/(quick.Children.Count*92));
            quick.LayoutTransform=new ScaleTransform(Math.Max(.48,size),Math.Max(.48,size));
        }
        void Clock() {
            DateTime now=DateTime.Now;
            var english=CultureInfo.GetCultureInfo(UiLanguage);
            Get<TextBlock>("Clock").Text=now.ToString("HH:mm",english);
            Get<TextBlock>("Date").Text=now.ToString("dddd, MMMM d",english);
        }
        void ToggleMotion() { data.Motion=!data.Motion; Changed(); Animate(); }
    }
}


