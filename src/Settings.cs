using System;
using System.Linq;
using System.Windows.Media.Animation;
using System.Windows.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Media;
using System.Windows.Shapes;
using Microsoft.Web.WebView2.Core;
using static System.Windows.Visibility;

namespace Vesper {
    partial class Browser {
        bool preferences;
        int section;
        readonly string[] sections={"Appearance","Home","Animations","Tabs","Keyboard shortcuts"};
        readonly string[] marks={"\uE790","\uE80F","\uE768","\uE8FD","\uE765"};
        readonly string[] colors={"#C0CCDE","#AC9AFF","#F3A1C2","#FF976F","#F3C65F","#69CEAE","#6DB5FF"};
        readonly SolidColorBrush surface=new SolidColorBrush(), contrast=new SolidColorBrush(), tint=new SolidColorBrush();
        readonly SolidColorBrush iconInk=new SolidColorBrush(), glass=new SolidColorBrush();
        CoreWebView2PreferredColorScheme ColorScheme => data.Theme==2 ? CoreWebView2PreferredColorScheme.Light:CoreWebView2PreferredColorScheme.Dark;
        StackPanel prefs=>Row("PrefsBody");
        void InitPreferences() {
            Get<Border>("Backdrop").MouseLeftButtonDown+=(s,e)=>{e.Handled=true;HidePreferences();};
            Row("PrefsLogo").Children.Add(Moon(26));
            var title=Label("Settings",20);title.FontFamily=new FontFamily("Segoe UI Semibold");title.Margin=new Thickness(10,0,0,0);
            Row("PrefsLogo").Children.Add(title);
            Tool("PrefsExit","\uE8BB","Close  Esc",HidePreferences);
            var filter=Get<TextBox>("Filter");
            filter.TextChanged+=(s,e)=>FilterPages();
            filter.KeyDown+=(s,e)=>{
                if(e.Key==System.Windows.Input.Key.Enter){
                    var first=Row("Categories").Children.OfType<Button>().FirstOrDefault(b=>b.Visibility==Visible);
                    if(first!=null) OpenPreferences((int)first.Tag);
                    e.Handled=true;
                }
            };
            BuildNavigation();
            ApplyTheme();
            win.Loaded+=(s,e)=>PrepareDialog();
        }
        static Color ColorOf(string hex)=>(Color)ColorConverter.ConvertFromString(hex);
        static bool ValidColor(string value)=>value!=null && value.Length==7 && value[0]=='#' && value.Skip(1).All(Uri.IsHexDigit);
        void ApplyTheme() {
            bool light=data.Theme==2, black=data.Theme==1;
            if(!ValidColor(data.AccentHex))data.AccentHex=colors[0];
            Accent.Color=ColorOf(data.AccentHex);
            var c=Accent.Color;
            // ScRGB channels are linear. Keep the dark ink unless black is needed to reach 4.5:1.
            double Luminance(Color color)=>.2126*color.ScR+.7152*color.ScG+.0722*color.ScB;
            var dark=ColorOf("#11141B");
            double lightness=Luminance(c)+.05;
            double onWhite=1.05/lightness, onDark=lightness/(Luminance(dark)+.05);
            contrast.Color=onWhite>=4.5 && onWhite>=onDark?Colors.White:onDark>=4.5?dark:Colors.Black;
            tint.Color=Color.FromArgb(light?(byte)94:(byte)55,c.R,c.G,c.B);
            TextInk.Color=ColorOf(light?"#171B24":black?"#FAFAFA":"#F4F5FB");
            Muted.Color=ColorOf(light?"#4D5666":black?"#BBBBBF":"#C6CBD4");
            Tile.Color=ColorOf(light?"#E3E7EF":black?"#222224":"#42454D");
            card.Color=ColorOf(light?"#FFFFFF":black?"#161617":"#33363D");
            line.Color=ColorOf(light?"#CED4DD":black?"#303033":"#4B4F57");
            surface.Color=ColorOf(light?"#F7F8FB":black?"#09090A":"#27292F");
            glass.Color=ColorOf(light?"#F5FFFFFF":black?"#EC0B0B0C":"#ED303239");
            iconInk.Color=(light?onWhite:onDark)>=3.5?c:TextInk.Color;
            win.Resources["ThemeText"]=TextInk.Clone();
            win.Resources["ThemeMuted"]=Muted.Clone();
            win.Resources["ThemeIcon"]=iconInk.Clone();
            win.Resources["ThemeCard"]=card.Clone();
            win.Resources["ThemeLine"]=line.Clone();
            win.Background=surface;
            win.Foreground=TextInk;
            win.Resources["Hover"]=Ink(light?"#1A182033":"#21FFFFFF");
            Get<Grid>("Home").Background=surface;
            Get<Grid>("Home").SetValue(TextBlock.ForegroundProperty,TextInk);
            Get<TextBlock>("Placeholder").Foreground=Muted;
            Get<Border>("Drawer").BorderBrush=line;
            Get<Border>("Dialog").BorderBrush=line;
            foreach(string id in new[]{"BottomLeft","BottomRight"})
                foreach(Button b in Row(id).Children) {b.Background=glass;b.Foreground=TextInk;}
            engine.Foreground=TextInk;
            ApplyShade();
            Get<Border>("PrefsHeader").BorderBrush=line;
            Get<Border>("SideRail").BorderBrush=line;
            Get<Border>("SideRail").Background=Ink(light?"#EBEDF4":black?"#030304":"#202227");
            Get<Border>("FilterBorder").Background=card;
            Get<Border>("FilterBorder").BorderBrush=line;
            Get<TextBox>("Filter").Foreground=TextInk;
            Get<TextBox>("Filter").CaretBrush=TextInk;
            Get<Border>("Selection").Background=Accent;
            var chrome=Row("Chrome");
            chrome.Background=surface;
            Get<DockPanel>("TitleBar").Background=Ink(light?"#EAEDF3":black?"#000000":"#1D1F24");
            Get<Border>("Pill").Background=Tile;
            address.Foreground=TextInk;address.CaretBrush=TextInk;
            query.Foreground=TextInk;query.CaretBrush=iconInk;
            Get<TextBlock>("Hint").Foreground=Muted;
            Get<TextBlock>("Status").Foreground=Muted;
            Get<Border>("Dialog").Background=surface;
            Get<Border>("Drawer").Background=surface;
            Get<Grid>("Preferences").SetValue(TextBlock.ForegroundProperty,TextInk);
            Get<Border>("Drawer").SetValue(TextBlock.ForegroundProperty,TextInk);
            var gradient=new LinearGradientBrush(iconInk.Color,light?ColorOf("#414957"):Colors.White,70);
            win.Resources["Sunset"]=gradient;
            ((Path)Row("BrandBar").Children[0]).Fill=gradient;
            ((Button)Row("Logo").Children[0]).Content=Moon(23);
            ((Path)Row("PrefsLogo").Children[0]).Fill=gradient;
            var go=(Button)Row("Submit").Children[0];go.Background=Accent;go.Foreground=contrast;
            Get<Border>("Busy").Background=Accent;
            Get<Border>("SearchBand").Background=glass;
            foreach(string id in new[]{"Nav","Caption","NewTab","Tools","Dismiss","PrefsExit"})
                foreach(Button b in Row(id).Children)b.Foreground=TextInk;
            Shortcuts();UpdateEngine();
            foreach(var t in tabs) {
                Paint(t);
                // Apply a new palette atomically, including the selected tab.
                (t.Header.Background as SolidColorBrush)?.BeginAnimation(SolidColorBrush.ColorProperty,null);
            }
            var profile=tabs.FirstOrDefault(t=>t.Core!=null)?.Core.Profile ?? standby?.CoreWebView2?.Profile;
            if(profile!=null && profile.PreferredColorScheme!=ColorScheme)profile.PreferredColorScheme=ColorScheme;
        }
        readonly SolidColorBrush card=new SolidColorBrush(),line=new SolidColorBrush();

        // The index uses the same titles and shortcut map as the actual controls.
        const string ThemeName="Browser theme",
            AccentName="Accent color",
            WallpaperName="New tab wallpaper",
            PickFile="Choose file…";
        const string DefaultEngine="Default search engine",
            OnHome="On the home page",
            TimeAndDate="Clock and date",
            EditLinks="Edit shortcuts",
            OpenNotes="Open notes";
        const string EnableAnimations="Enable animations",
            Effects="Individual effects",
            Character="Character and GIF playback",
            Weather="Snow or shooting stars",
            TransitionsName="Interface transitions";
        const string RestoreTabs="Restore tabs on startup",
            PreloadTab="Preload a web tab",
            SleepTabsLabel="Put background tabs to sleep";
        static readonly string[] themeNames={"Graphite","Black","Light"};
        static readonly string[] wallNames={"Mist","Eclipse","Custom"};
        static readonly string[] keyMap={
            "New tab|Ctrl + T",
            "Close tab|Ctrl + W  /  Ctrl + F4",
            "Reopen closed tab|Ctrl + Shift + T",
            "Next or previous tab|Ctrl + Tab  /  Ctrl + Shift + Tab",
            "Select tab by number|Ctrl + 1 … 9",
            "Address bar|Ctrl + L  /  Alt + D  /  F6",
            "History|Ctrl + H",
            "Downloads|Ctrl + J",
            "Bookmark this page|Ctrl + D",
            "Bookmarks|Ctrl + Shift + O",
            "Reload page|Ctrl + R  /  F5",
            "Reload without cache|Ctrl + Shift + R",
            "Zoom|Ctrl + plus, minus, 0",
            "Back or forward|Alt + ←  /  Alt + →",
            "Home|Alt + Home",
            "Full screen|F11",
            "Settings|Ctrl + ,",
            "Close window|Alt + F4"
        };
        static readonly string[][] settingsLabels={
            new[]{ThemeName,AccentName,WallpaperName,PickFile}.Concat(themeNames).Concat(wallNames).ToArray(),
            new[]{DefaultEngine,OnHome,TimeAndDate,EditLinks,OpenNotes}.Concat(Profile.Providers).ToArray(),
            new[]{EnableAnimations,Effects,Character,Weather,TransitionsName},
            new[]{RestoreTabs,PreloadTab,SleepTabsLabel},
            keyMap
        };
        static string SearchTerm(string s)=>s.Replace('’','\'').Replace('ʼ','\'').Replace(" ","");
        readonly string[] keywords={
            "appearance theme light white gray grey graphite dark black midnight color colour accent background wallpaper photo gif png jpg image",
            "home start page search engine google bing duckduckgo time date clock shortcuts notes",
            "animations effects motion transitions snow shooting stars gif character",
            "tabs speed memory performance restore webview startup sleeping background suspend",
            "keyboard shortcuts keys hotkeys ctrl tab history downloads bookmarks zoom"
        };
        int modalVersion;
        bool prepared;
        async void PrepareDialog(){
            // Decode once outside the input event and marshal only frozen bitmaps back.
            var previews=await Task.Run(()=>{
                try{return new[]{BuiltIn(0,400),BuiltIn(1,400)};}catch{return null;}
            });
            if(closing || preferences)return;
            if(previews!=null){thumbs[0]=previews[0];thumbs[1]=previews[1];}
            await win.Dispatcher.InvokeAsync(()=>{
                if(!preferences && !closing){
                    section=0;RenderPreferences();prepared=true;
                }
            },DispatcherPriority.ApplicationIdle);
        }
        void BuildNavigation() {
            for(int i=0;i<sections.Length;i++) {
                int n=i;
                keywords[n]=SearchTerm(sections[n]+"\n"+string.Join("\n",settingsLabels[n])+"\n"+keywords[n]);
                var group=new StackPanel {Orientation=Orientation.Horizontal,Margin=new Thickness(12,0,0,0)};
                var mark=Glyph(marks[n],16);mark.Margin=new Thickness(0,0,12,0);
                var text=Label(sections[n]);text.FontFamily=new FontFamily("Segoe UI Semibold");
                group.Children.Add(mark);group.Children.Add(text);
                var b=Btn(group,null,()=>OpenPreferences(n),double.NaN,42);
                b.HorizontalContentAlignment=HorizontalAlignment.Left;
                b.Tag=n;b.Margin=new Thickness(0,0,0,5);
                Row("Categories").Children.Add(b);
            }
        }
        void FilterPages() {
            string term=SearchTerm(Get<TextBox>("Filter").Text.Trim());
            Get<TextBlock>("FilterHint").Visibility=term==""?Visible:Collapsed;
            int match=-1;
            foreach(Button b in Row("Categories").Children){
                int n=(int)b.Tag;
                bool hit=keywords[n].IndexOf(term,StringComparison.CurrentCultureIgnoreCase)>=0;
                if(hit && match<0)match=n;
                b.Visibility=hit?Visible:Collapsed;
            }
            Get<TextBlock>("NoResults").Visibility=match<0?Visible:Collapsed;
            if(preferences && match>=0 && Row("Categories").Children[section].Visibility!=Visible)OpenPreferences(match);
            else Highlight(false);
        }
        void Highlight(bool move) {
            int y=0;
            foreach(Button b in Row("Categories").Children){
                int n=(int)b.Tag;
                b.Foreground=n==section?contrast:Muted;
                if(n<section && b.Visibility==Visible)y+=47;
            }
            var indicator=Get<Border>("Selection");
            indicator.Visibility=Row("Categories").Children[section].Visibility;
            var slide=(TranslateTransform)indicator.RenderTransform;
            double from=slide.Y;slide.Y=y;
            slide.BeginAnimation(TranslateTransform.YProperty,move&&Transitions?Ease(from,y,195):null);
        }
        void Settings()=>OpenPreferences(0);
        void AnimationSettings()=>OpenPreferences(2);
        async void BlurSite(Tab tab,int version) {
            // A hosted WebView has its own HWND, so WPF cannot blur it directly.
            // Keep this transient frame in memory only while the modal is open.
            if(tab.Core==null)return;
            try {
                using(var stream=new System.IO.MemoryStream()){
                    await tab.Core.CapturePreviewAsync(CoreWebView2CapturePreviewImageFormat.Png,stream);
                    if(!preferences || version!=modalVersion || current!=tab || closing)return;
                    stream.Position=0;
                    Get<Image>("SiteFrame").Source=Decode(stream,0);
                }
            } catch(Exception) { /* A tab that is navigating can lack a frame. */ }
        }
        void EnterPage(FrameworkElement visual,double dx,double dy,int ms) {
            visual.BeginAnimation(UIElement.OpacityProperty,null);
            visual.Opacity=1;
            if(!Transitions){visual.RenderTransform=Transform.Identity;return;}
            var shift=new TranslateTransform(dx,dy);
            visual.RenderTransform=shift;
            visual.Opacity=0;
            // Start on the rendered layout, never during creation of the controls.
            win.Dispatcher.BeginInvoke(DispatcherPriority.Loaded,new Action(()=>{
                if(visual.RenderTransform!=shift)return;
                visual.Opacity=1;shift.X=shift.Y=0;
                if(!visual.IsVisible || !Transitions)return;
                if(dx!=0)shift.BeginAnimation(TranslateTransform.XProperty,Ease(dx,0,ms));
                if(dy!=0)shift.BeginAnimation(TranslateTransform.YProperty,Ease(dy,0,ms));
                visual.BeginAnimation(UIElement.OpacityProperty,Ease(0,1,ms));
            }));
        }
        void OpenPreferences(int page) {
            bool opening=!preferences;
            if(!opening && section==page)return;
            int direction=Math.Sign(page-section);
            if(opening) {
                if(full)Fullscreen(false);
                HideDrawer(true);
                Get<TextBox>("Filter").Clear();
                preferences=true;modalVersion++;
                StopScene();
                if(current?.View!=null){
                    BlurSite(current,modalVersion);
                    current.View.Visibility=Collapsed;
                }
                Get<Grid>("Interface").Effect=SoftFocus();
                Get<Grid>("Preferences").Visibility=Visible;
                ((Button)Row("PrefsExit").Children[0]).Focus();
            }
            section=page;
            if(!prepared || page!=0)RenderPreferences();
            prepared=false;
            Highlight(!opening);
            Get<ScrollViewer>("PrefsScroll").ScrollToTop();
            if(opening){
                EnterPage(Get<Border>("Dialog"),0,9,205);
                EnterPage(Get<Border>("Backdrop"),0,0,180);
            } else {
                EnterPage(prefs,13*direction,0,190);
                EnterPage(Get<TextBlock>("PrefsTitle"),6*direction,0,160);
            }
        }
        void HidePreferences() {
            if(!preferences)return;
            preferences=false;modalVersion++;
            Get<Grid>("Preferences").Visibility=Collapsed;
            Get<Grid>("Interface").Effect=null;Get<Image>("SiteFrame").Source=null;
            if(current?.View!=null){current.View.Visibility=Visible;current.View.Focus();}
            else query.Focus();
            Animate();
        }
        Button SettingButton(object content,Action run,bool active=false,int height=40) {
            var b=Btn(content,null,run,double.NaN,height);
            b.Background=active?tint:card;b.Foreground=TextInk;b.Margin=new Thickness(3,3,3,3);b.BorderBrush=line;b.BorderThickness=new Thickness(1);
            if(active){ b.BorderBrush=Accent;b.BorderThickness=new Thickness(1); }
            return b;
        }
        void Caption(string text) {
            var label=Label(text,15);label.Margin=new Thickness(5,16,4,7);label.FontWeight=FontWeights.SemiBold;
            prefs.Children.Add(label);
        }
        void Tip(string text) {
            prefs.Children.Add(new TextBlock {Text=text,Foreground=Muted,TextWrapping=TextWrapping.Wrap,FontSize=13,Margin=new Thickness(6,6,4,9)});
        }
        void Choices(string[] choices,int picked,Action<int> choose) {
            var items=new UniformGrid {Rows=1};
            for(int i=0;i<choices.Length;i++) {
                int n=i;items.Children.Add(SettingButton(choices[i],()=>{choose(n);Changed();RenderPreferences();},picked==i));
            }
            prefs.Children.Add(items);
        }
        void Toggle(string name,bool on,Action change) {
            var row=new DockPanel {Margin=new Thickness(14,0,14,0)};
            var pill=new Border {Width=38,Height=22,CornerRadius=new CornerRadius(12),Background=on?Accent:Ink(data.Theme==2?"#ABB0BD":"#55565E")};
            pill.Child=new Ellipse {Height=16,Width=16,Margin=new Thickness(3),Fill=on?contrast:Brushes.White,HorizontalAlignment=on?HorizontalAlignment.Right:HorizontalAlignment.Left};
            DockPanel.SetDock(pill,Dock.Right);row.Children.Add(pill);row.Children.Add(Label(name));
            var b=SettingButton(row,()=>{ change();Changed();RenderPreferences(); },false,57);
            b.HorizontalContentAlignment=HorizontalAlignment.Stretch;prefs.Children.Add(b);
        }
        static System.Collections.Generic.IEnumerable<Control> PreferenceInputs(DependencyObject parent) {
            foreach(var child in LogicalTreeHelper.GetChildren(parent)){
                if(child is Button || child is TextBox)yield return (Control)child;
                else if(child is DependencyObject item)
                    foreach(var input in PreferenceInputs(item))yield return input;
            }
        }
        void RenderPreferences() {
            int focused=prefs.IsKeyboardFocusWithin
                ?PreferenceInputs(prefs).ToList().FindIndex(c=>c.IsKeyboardFocusWithin):-1;
            prefs.Children.Clear();
            Get<TextBlock>("PrefsTitle").Text=sections[section];
            switch(section){
                case 0:Appearance();break;
                case 1:
                    Caption(DefaultEngine);
                    Choices(Profile.Providers,data.Engine,n=>{data.Engine=n;UpdateEngine();});
                    Caption(OnHome);
                    Toggle(TimeAndDate,data.ShowTime,()=>{data.ShowTime=!data.ShowTime;Layout();});
                    prefs.Children.Add(SettingButton(EditLinks,()=>{HidePreferences();Manage();}));
                    prefs.Children.Add(SettingButton(OpenNotes,()=>{HidePreferences();Notes();}));
                    break;
                case 2:
                    Toggle(EnableAnimations,data.Motion,()=>data.Motion=!data.Motion);
                    Caption(Effects);
                    Toggle(Character,!data.StillPortrait,()=>data.StillPortrait=!data.StillPortrait);
                    Toggle(Weather,!data.NoMeteors,()=>data.NoMeteors=!data.NoMeteors);
                    Toggle(TransitionsName,!data.NoTransitions,()=>data.NoTransitions=!data.NoTransitions);
                    Tip("Pausing animations on the home page keeps your effect settings. The wallpaper pauses while you browse.");
                    break;
                case 3:
                    Toggle(RestoreTabs,data.Restore,()=>data.Restore=!data.Restore);
                    Toggle(PreloadTab,!data.LowMemory,()=>{
                        data.LowMemory=!data.LowMemory;
                        if(data.LowMemory)DiscardStandby();else WarmSoon();
                    });
                    Tip("Prepare one blank web tab on the home page for faster browsing. It is released after 45 seconds of inactivity.");
                    Caption(SleepTabsLabel);
                    int[] times={1,5,15,0};
                    Choices(new[]{"1 min","5 min","15 min","Never"},Array.IndexOf(times,data.SleepMinutes),n=>data.SleepMinutes=times[n]);
                    Tip("Sleep pauses background scripts to save CPU. For lower memory use on simple pages, try Never. Audio and camera or microphone activity can keep a tab awake.");
                    break;
                case 4:
                    foreach(var entry in keyMap) {
                        var pair=entry.Split('|');var row=new DockPanel {Margin=new Thickness(4,8,8,8)};
                        var key=Label(pair[1],13);key.Foreground=Muted;DockPanel.SetDock(key,Dock.Right);
                        row.Children.Add(key);row.Children.Add(Label(pair[0]));prefs.Children.Add(row);
                    }
                    break;
            }
            if(focused>=0)PreferenceInputs(prefs).ElementAtOrDefault(focused)?.Focus();
        }
        StackPanel Group(string title,Button action=null){
            var box=new StackPanel();
            var top=new DockPanel {Margin=new Thickness(1,0,1,12)};
            if(action!=null){DockPanel.SetDock(action,Dock.Right);top.Children.Add(action);}
            var label=Label(title,15);label.FontFamily=new FontFamily("Segoe UI Semibold");
            top.Children.Add(label);box.Children.Add(top);
            prefs.Children.Add(new Border{Child=box,BorderBrush=line,BorderThickness=new Thickness(1),
                Background=card,CornerRadius=new CornerRadius(15),Padding=new Thickness(16,14,16,15),Margin=new Thickness(0,0,0,10)});
            return box;
        }
        Border CheckBadge(){
            var tick=Glyph("\uE73E",11);tick.HorizontalAlignment=HorizontalAlignment.Center;tick.Foreground=contrast;
            return new Border{Width=20,Height=20,Child=tick,CornerRadius=new CornerRadius(10),Background=Accent,
                HorizontalAlignment=HorizontalAlignment.Right,VerticalAlignment=VerticalAlignment.Top,Margin=new Thickness(7)};
        }
        Button PreviewTile(Grid content,Action click,bool selected,string tip,int height) {
            content.Height=height-(selected?4:2);
            var b=Btn(content,tip,click,double.NaN,height);
            b.HorizontalContentAlignment=HorizontalAlignment.Stretch;
            b.BorderBrush=selected?Accent:line;b.BorderThickness=new Thickness(selected?2:1);
            b.Margin=new Thickness(4,0,4,0);b.Background=Tile;
            return b;
        }
        void Themes(){
            var box=Group(ThemeName);
            var themes=new UniformGrid {Rows=1,Margin=new Thickness(-4,0,-4,0)};
            var names=themeNames;
            for(int i=0;i<3;i++){
                int n=i;
                var grid=new Grid();
                var mini=new Grid {Height=44,VerticalAlignment=VerticalAlignment.Top,Margin=new Thickness(6,6,6,0)};
                mini.Children.Add(new Border{CornerRadius=new CornerRadius(5),Background=Ink(new[]{"#1D1F24","#000000","#F9FAFD"}[n])});
                var bar=new DockPanel{Margin=new Thickness(8,7,8,0),VerticalAlignment=VerticalAlignment.Top,Height=8};
                var currentTab=new Border{Width=34,CornerRadius=new CornerRadius(3),Background=Ink(new[]{"#555861","#333336","#B8C0D4"}[n])};
                bar.Children.Add(currentTab);
                bar.Children.Add(new Border{CornerRadius=new CornerRadius(3),Background=currentTab.Background,Opacity=.42,Margin=new Thickness(5,0,0,0)});
                mini.Children.Add(bar);
                mini.Children.Add(new Border{Background=Ink(new[]{"#42454D","#222224","#DEE3EC"}[n]),CornerRadius=new CornerRadius(4),Height=11,Margin=new Thickness(14,14,14,0)});
                grid.Children.Add(mini);
                var label=Label(names[n],13);label.HorizontalAlignment=HorizontalAlignment.Center;
                label.VerticalAlignment=VerticalAlignment.Bottom;label.Margin=new Thickness(0,0,0,7);label.Foreground=TextInk;
                grid.Children.Add(label);
                if(data.Theme==n){
                    var badge=CheckBadge();badge.VerticalAlignment=VerticalAlignment.Bottom;
                    badge.Margin=new Thickness(0,0,8,5);grid.Children.Add(badge);
                }
                themes.Children.Add(PreviewTile(grid,()=>{data.Theme=n;ApplyTheme();Changed();RenderPreferences();},data.Theme==n,names[n],84));
            }
            box.Children.Add(themes);
        }
        void AccentControls(){
            var box=Group(AccentName);
            var row=new DockPanel();
            var hex=new TextBox {Text=data.AccentHex,Width=82,FontSize=13,MaxLength=7,Foreground=TextInk,CaretBrush=TextInk,Padding=new Thickness(8,0,0,0)};
            var custom=new Border{Background=surface,BorderThickness=new Thickness(1),BorderBrush=line,CornerRadius=new CornerRadius(9),Height=36};
            void Pick(string value) {
                if(!ValidColor(value)){custom.BorderBrush=Ink("#E67574");hex.SelectAll();hex.Focus();return;}
                data.AccentHex=value.ToUpperInvariant();ApplyTheme();Changed();RenderPreferences();
            }
            var pair=new StackPanel {Orientation=Orientation.Horizontal};
            var apply=Btn(Glyph("\uE73E",15),"Apply #RRGGBB",()=>Pick(hex.Text),32,30);
            apply.Foreground=TextInk;
            hex.KeyDown+=(s,e)=>{if(e.Key==System.Windows.Input.Key.Enter){e.Handled=true;Pick(hex.Text);}};
            pair.Children.Add(hex);pair.Children.Add(apply);custom.Child=pair;
            DockPanel.SetDock(custom,Dock.Right);row.Children.Add(custom);
            var palette=new UniformGrid{Rows=1,MaxWidth=342,HorizontalAlignment=HorizontalAlignment.Left};
            foreach(string color in colors) {
                var sample=new Grid{Width=35,Height=35};
                sample.Children.Add(new Ellipse{Fill=Ink(color),Margin=new Thickness(4)});
                if(color==data.AccentHex){
                    sample.Children.Add(new Ellipse{Stroke=Accent,StrokeThickness=1.5});
                    var tick=Glyph("\uE73E",12);tick.HorizontalAlignment=HorizontalAlignment.Center;tick.Foreground=contrast;sample.Children.Add(tick);
                }
                palette.Children.Add(Btn(sample,color,()=>Pick(color),43,37));
            }
            row.Children.Add(palette);box.Children.Add(row);
        }
        void Appearance() {
            Themes();
            AccentControls();
            var upload=Btn(PickFile,"PNG, JPG, JPEG, GIF",Import,119,30);
            upload.Background=Tile;upload.Foreground=TextInk;upload.FontSize=13;
            var box=Group(WallpaperName,upload);
            var walls=new UniformGrid{Rows=1,Margin=new Thickness(-4,0,-4,0)};
            for(int i=0;i<3;i++){
                int n=i;
                bool present=i!=2||HasCustom;
                var content=new Grid();
                var tile=new Border {CornerRadius=new CornerRadius(7)};
                if(present)tile.Background=new ImageBrush(Thumbnail(n)){Stretch=Stretch.UniformToFill};
                else { tile.Background=surface;var g=Glyph("\uE710",22);g.HorizontalAlignment=HorizontalAlignment.Center;g.Margin=new Thickness(0,0,0,16);g.Foreground=TextInk;tile.Child=g; }
                content.Children.Add(tile);
                if(present)content.Children.Add(new Border{CornerRadius=new CornerRadius(7),Background=new LinearGradientBrush(Colors.Transparent,Color.FromArgb(213,5,6,11),90),VerticalAlignment=VerticalAlignment.Bottom,Height=55});
                var text=Label(wallNames[i],13);text.FontWeight=FontWeights.SemiBold;
                text.VerticalAlignment=VerticalAlignment.Bottom;text.Margin=new Thickness(12,0,12,9);
                text.Foreground=present?Brushes.White:TextInk;
                if(!present)text.HorizontalAlignment=HorizontalAlignment.Center;
                content.Children.Add(text);
                if(data.Wallpaper==n)content.Children.Add(CheckBadge());
                walls.Children.Add(PreviewTile(content,()=>{if(present)SwitchWall(n);else Import();},data.Wallpaper==i,text.Text,101));
            }
            box.Children.Add(walls);
        }
    }
}

