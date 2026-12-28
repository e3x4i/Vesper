using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Shapes;
using System.Windows.Threading;
using Microsoft.Web.WebView2.Core;
using static System.Windows.Visibility;

namespace Vesper {
    partial class Browser {
        StackPanel Panel(string title) {
            Fullscreen(false);
            ShowDrawer();
            Get<TextBlock>("Section").Text=title;
            ClearLibrary();
            var p=Row("Body");p.Children.Clear();
            ((ScrollViewer)p.Parent).ScrollToTop();
            return p;
        }
        void Dismiss() {
            bool restore=Get<Border>("Drawer").IsKeyboardFocusWithin;
            HideDrawer();
            if(restore) {
                if(current?.View!=null)current.View.Focus();
                else query.Focus();
            }
        }
        void Info(string text) {
            Row("Body").Children.Add(new TextBlock { Text=text, Foreground=Muted, FontSize=13, TextWrapping=TextWrapping.Wrap, Margin=new Thickness(3,12,4,9) });
        }
        Button Option(string text,Action clicked,bool check=false) {
            var b=Btn(Label(text),null,clicked,double.NaN,39);
            b.HorizontalContentAlignment=HorizontalAlignment.Left;
            b.Background=check?tint:Tile;b.Foreground=TextInk;
            b.Padding=new Thickness(12,0,8,0);
            b.Margin=new Thickness(0,2,3,2);
            Row("Body").Children.Add(b);return b;
        }
        TextBox Input(string value) {
            var b=new TextBox { Background=Tile,Foreground=TextInk,CaretBrush=TextInk, Padding=new Thickness(9), Margin=new Thickness(0,3,3,5),Text=value,MaxLength=8192 };
            Row("Body").Children.Add(b);return b;
        }
        void TabMenu(Tab t) {
            Panel("Tab");
            Info(t.Title);
            Option("Duplicate tab",()=>Add(t.Url));
            if(t.Core!=null)Option(t.Core.IsMuted?"Unmute tab":"Mute tab",()=>{
                if(t.Core!=null)t.Core.IsMuted=!t.Core.IsMuted;
                Paint(t);Dismiss();
            });
            if(tabs.Count>1)Option("Close other tabs",()=>{
                Select(t);
                foreach(var tab in tabs.Where(x=>x!=t).ToArray())Close(tab);
            });
            Option("Close tab",()=>{Dismiss();Close(t);});
        }
        void Notes() {
            Panel("Notes");
            Info("Notes are saved automatically on this PC.");
            var box=Input(data.Notes);box.MaxLength=100000;box.AcceptsReturn=true;box.TextWrapping=TextWrapping.Wrap;
            box.VerticalContentAlignment=VerticalAlignment.Top;box.Height=310;box.VerticalScrollBarVisibility=ScrollBarVisibility.Auto;
            box.TextChanged+=(s,e)=>{data.Notes=box.Text;Changed();};
            box.Focus();box.CaretIndex=box.Text.Length;
        }
        void Bookmark() {
            if(current.Url=="")return;
            if(data.Favorites.RemoveAll(x=>x.Url==current.Url)==0)
                data.Favorites.Insert(0,new Link(current.Title,current.Url));
            Changed();Update();
            if(Get<Border>("Drawer").IsVisible && Get<TextBlock>("Section").Text=="Bookmarks")Library(false);
        }
        sealed class LibraryEntry {
            public Link Item;
            public string Url=>Item.Url;
            public string Host=>new Uri(Url).Host;
            public string Title=>string.IsNullOrWhiteSpace(Item.Title)?Host:Item.Title.Replace('\r',' ').Replace('\n',' ');
        }
        void ClearHistory() {
            data.History.Clear();closed.Clear();Changed();Library(true);
        }
        void ClearLibrary() {
            var slot=Get<Border>("LibrarySlot");
            slot.Child=null;slot.Visibility=Collapsed;
        }
        void Library(bool history) {
            Panel(history?"History":"Bookmarks");
            var list=history?data.History:data.Favorites;
            TextBox filter=null;
            if(list.Count==0)Info(history?"No browsing history yet.":"Press Ctrl+D or click the star in the address bar to add a bookmark.");
            else { Info("Search by title or address");filter=Input(""); }
            if(history && (list.Count>0 || closed.Count>0))Option(list.Count>0?"Clear history":"Clear recently closed tabs",()=>{
                Panel("Clear history?");
                Info("This clears browsing history and recently closed tabs. Open tabs, bookmarks and site data will stay on this device.");
                Option("Clear",ClearHistory,true);
                Option("Cancel",()=>Library(true)).Focus();
            });
            if(filter==null){ ((Button)Row("Dismiss").Children[0]).Focus();return; }
            // A separate, bounded viewport lets WPF recycle rows instead of measuring the whole history.
            var slot=Get<Border>("LibrarySlot");
            var results=new ListBox {
                ItemTemplate=(DataTemplate)win.Resources["LibraryRow"],ItemContainerStyle=(Style)win.Resources["LibraryContainer"],
                Background=Brushes.Transparent,Foreground=TextInk,BorderThickness=new Thickness(0),Padding=new Thickness(0)
            };
            ScrollViewer.SetCanContentScroll(results,true);
            ScrollViewer.SetHorizontalScrollBarVisibility(results,ScrollBarVisibility.Disabled);
            VirtualizingPanel.SetIsVirtualizing(results,true);
            VirtualizingPanel.SetVirtualizationMode(results,VirtualizationMode.Recycling);
            VirtualizingPanel.SetScrollUnit(results,ScrollUnit.Pixel);
            slot.Child=results;slot.Visibility=Visible;
            var entries=list.Select(item=>new LibraryEntry{Item=item}).ToList();
            results.ItemsSource=entries;
            bool pending=false;
            filter.TextChanged+=(s,e)=>{
                if(pending)return;
                pending=true;
                win.Dispatcher.BeginInvoke(DispatcherPriority.Background,new Action(()=>{
                    pending=false;
                    if(slot.Child!=results || !drawerOpen)return;
                    string term=filter.Text.Trim();
                    results.Items.Filter=value=>{
                        var item=((LibraryEntry)value).Item;
                        return term.Length==0 || (item.Title??"").IndexOf(term,StringComparison.CurrentCultureIgnoreCase)>=0 ||
                            item.Url.IndexOf(term,StringComparison.OrdinalIgnoreCase)>=0;
                    };
                    if(results.Items.Count>0)results.ScrollIntoView(results.Items[0]);
                }));
            };
            results.AddHandler(Button.ClickEvent,new RoutedEventHandler((s,e)=>{
                if(!(e.OriginalSource is Button b) || !(b.DataContext is LibraryEntry entry))return;
                e.Handled=true;
                if((string)b.Tag=="Open"){ Navigate(current,entry.Url);return; }
                list.Remove(entry.Item);entries.Remove(entry);Changed();Update();
                if(list.Count==0)Library(history);
                else {results.Items.Refresh();filter.Focus();}
            }));
            results.PreviewMouseDown+=(s,e)=>{
                if(e.ChangedButton!=MouseButton.Middle)return;
                var node=e.OriginalSource as DependencyObject;
                while(node!=null && node!=results && !(node is Button))
                    node=node is FrameworkContentElement content?content.Parent:VisualTreeHelper.GetParent(node);
                if(node is Button b && (string)b.Tag=="Open" && b.DataContext is LibraryEntry entry){
                    e.Handled=true;Add(entry.Url);
                }
            };
            filter.Focus();
        }
        sealed class RecentDownload {
            public string Name;
            public CoreWebView2DownloadState State;
        }
        readonly List<RecentDownload> recentDownloads=new List<RecentDownload>();
        bool ShowingDownloads=>drawerOpen && Get<TextBlock>("Section").Text=="Downloads";
        void TrackDownloads(CoreWebView2 core) {
            core.DownloadStarting+=(s,e)=>{
                var op=e.DownloadOperation;
                var item=new RecentDownload();
                recentDownloads.Insert(0,item);
                if(recentDownloads.Count>20)recentDownloads.RemoveAt(20);
                void UpdateDownload(object sender,object args) {
                    if(closing)return;
                    string path=op.ResultFilePath??"";
                    item.Name=path.Substring(Math.Max(path.LastIndexOf('\\'),path.LastIndexOf('/'))+1);
                    if(string.IsNullOrWhiteSpace(item.Name))item.Name="File";
                    item.State=op.State;
                    if(ShowingDownloads)ShowRecentDownloads();
                    if(item.State==CoreWebView2DownloadState.Completed ||
                        (item.State==CoreWebView2DownloadState.Interrupted && !op.CanResume))
                        op.StateChanged-=UpdateDownload;
                }
                op.StateChanged+=UpdateDownload;
                UpdateDownload(null,null);
            };
        }
        void ShowRecentDownloads() {
            Row("Body").Children.Clear();
            Info(recentDownloads.Count==0?"No downloads in this session yet.":"Recent downloads in this session");
            foreach(var item in recentDownloads){
                var name=Label(item.Name);
                name.ToolTip=item.Name;name.Margin=new Thickness(3,10,3,0);
                Row("Body").Children.Add(name);
                string status=item.State==CoreWebView2DownloadState.Completed?"Completed":
                    item.State==CoreWebView2DownloadState.Interrupted?"Interrupted":"Downloading";
                var state=Label(status,12);state.Foreground=Muted;state.Margin=new Thickness(3,2,3,6);
                Row("Body").Children.Add(state);
            }
            Info("Press Ctrl+J on an open website to manage downloads.");
        }
        void Downloads() {
            if(ShowingDownloads){Dismiss();return;}
            var core=current.Core;
            if(core==null) {
                Panel("Downloads");ShowRecentDownloads();
                ((Button)Row("Dismiss").Children[0]).Focus();return;
            }
            HideDrawer(true);
            if(core.IsDefaultDownloadDialogOpen)core.CloseDefaultDownloadDialog();
            else core.OpenDefaultDownloadDialog();
        }
        void Providers() {
            Panel("Search engine");
            foreach(string name in Profile.Providers)Option(name,()=>{
                data.Engine=Array.IndexOf(Profile.Providers,name);UpdateEngine();Changed();Dismiss();
                if(current.Url=="")query.Focus();else address.Focus();
            },Profile.Providers[data.Engine]==name);
        }
        void UpdateEngine() {
            var content=new StackPanel {Orientation=Orientation.Horizontal};
            if(data.Engine==0)content.Children.Add(Brand("google.com"));
            else content.Children.Add(Glyph("\uE721",20));
            var arrow=Glyph("\uE70D",10);arrow.Margin=new Thickness(9,0,0,0);content.Children.Add(arrow);
            engine.Content=content;engine.ToolTip=Profile.Providers[data.Engine]+" · Choose search engine";
            Get<TextBlock>("Placeholder").Text="Search with "+Profile.Providers[data.Engine]+" or enter a web address";
        }
        void Manage() {
            Panel("Shortcuts");
            foreach(var item in data.Shortcuts)Option(item.Title,()=>Edit(item));
            if(data.Shortcuts.Count<6)Option("+  Add shortcut",()=>Edit(null));
        }
        void Edit(Link item) {
            Panel(item==null?"New shortcut":"Edit shortcut");
            Info("Name");var title=Input(item?.Title??"");title.MaxLength=30;
            Info("Web address");var url=Input(item?.Url??"");
            var warning=Label("",13);warning.Foreground=Accent;Row("Body").Children.Add(warning);
            Option("Save",()=>{
                var value=data.Resolve(url.Text,false);
                if(!Profile.Web(value)) {warning.Text="Check the web address";return;}
                var name=title.Text.Trim();
                if(name.Length==0)name=new Uri(value).Host;
                var link=new Link(name,value);
                if(item==null)data.Shortcuts.Add(link);else data.Shortcuts[data.Shortcuts.IndexOf(item)]=link;
                Shortcuts();Changed();Dismiss();
            },true);
            if(item!=null)Option("Remove shortcut",()=>{data.Shortcuts.Remove(item);Shortcuts();Changed();Dismiss();});
            title.Focus();
        }
        void Shortcuts() {
            var grid=Get<System.Windows.Controls.Primitives.UniformGrid>("Quick");grid.Children.Clear();
            foreach(var item in data.Shortcuts.Concat(new Link[]{null})) {
                var content=new StackPanel {Width=88};
                var tile=new Border {Background=glass,BorderThickness=new Thickness(1),BorderBrush=line,
                    Width=56,Height=56,CornerRadius=new CornerRadius(17),HorizontalAlignment=HorizontalAlignment.Center,
                    Child=item==null?(UIElement)Glyph("\uE710",19):Brand(new Uri(item.Url).Host),
                    VerticalAlignment=VerticalAlignment.Center};
                ((FrameworkElement)tile.Child).HorizontalAlignment=HorizontalAlignment.Center;
                content.Children.Add(tile);
                var label=Label(item?.Title??(data.Shortcuts.Count<6?"Add":"Edit"),13);
                label.TextAlignment=TextAlignment.Center;label.Margin=new Thickness(2,10,2,0);
                content.Children.Add(label);
                var b=Btn(content,item?.Url??"Manage shortcuts",()=>{
                    if(item!=null)Navigate(current,item.Url);
                    else if(data.Shortcuts.Count<6)Edit(null);else Manage();
                },92,98);
                Lift(b,tile);
                b.MouseRightButtonUp+=(s,e)=>{ if(item!=null)Edit(item);else Manage(); };
                b.PreviewMouseDown+=(s,e)=>{if(e.ChangedButton==MouseButton.Middle && item!=null)Add(item.Url);};
                grid.Children.Add(b);
            }
            Layout();
        }
        FrameworkElement Brand(string host) {
            var canvas=new Canvas {Width=24,Height=24,VerticalAlignment=VerticalAlignment.Center};
            void Draw(string color,string path) {
                Brush fill=data.Theme==0?Ink(color):color=="White" && host.EndsWith("youtube.com")?glass:TextInk;
                canvas.Children.Add(new Path {Fill=fill,Data=Geometry.Parse(path)});
            }
            switch(host.StartsWith("www.")?host.Substring(4):host) {
                case "google.com":
                    Draw("#4285F4","M23 12 L23 10 H12 V14.5 H18.3 Q18 16.6 16 18 L19.7 20.8 Q23.4 17.6 23 12");
                    Draw("#34A853","M19.7 20.8 Q16.8 23.4 12 23.4 Q4.6 23.4 1.8 17 L5.6 14 Q7.2 19 12 19 Q14.5 19 16 18 Z");
                    Draw("#FBBC05","M1.8 17 Q-.6 12 1.8 7 L5.6 10 Q5 12 5.6 14 Z");
                    Draw("#EA4335","M1.8 7 Q4.8 .6 12 .6 Q16.7 .6 20 3.7 L16.7 7 Q14.8 5 12 5 Q7.2 5 5.6 10 Z");
                    break;
                case "youtube.com":
                    Draw("#FF243C","M0 12 Q0 5 3 4.6 Q12 3.6 21 4.6 Q24 5 24 12 Q24 19 21 19.4 Q12 20.4 3 19.4 Q0 19 0 12");
                    Draw("White","M10 8 L16 12 L10 16 Z");break;
                case "github.com":
                    Draw("White","M9 23.5 A11.8 11.8 0 1 1 15 23.5 L15 20 Q15 18 14 17 Q21 16.5 19.5 10 Q19.2 9 18 8 Q18.5 6.8 18 5 Q16.4 5 14.6 6.3 Q12 5.6 9.4 6.3 Q7.3 5 6 5 Q5.5 6.5 6 8 Q3 10.5 5 14.5 Q6 16.6 10 17 L9.3 18.6 Q7 19.6 6 18 Q4 16 3.4 17 Q5 17.6 5.5 19 Q6.5 21 9 20.4 Z");break;
                case "discord.com":
                    Draw("#7985FF","M.5 17 Q.8 9 5 5 Q7 4 9 4 L10 6 H14 L15 4 Q18 4.4 20 5.5 Q23.6 11 23.6 17 Q21 19.4 17 20 L15.6 18 L18 16.7 Q12 19 6 16.7 L8.4 18 L7 20 Q3.4 19.4 .5 17 Z M6.4 12.5 A2 2.3 0 1 0 10.4 12.5 A2 2.3 0 1 0 6.4 12.5 M13.6 12.5 A2 2.3 0 1 0 17.6 12.5 A2 2.3 0 1 0 13.6 12.5");break;
                case "mail.google.com":
                    Draw("#5091FA","M1 7 L5 9 V20 H2 Q1 20 1 19 Z");
                    Draw("#40BD7C","M23 7 L19 9 V20 H22 Q23 20 23 19 Z");
                    Draw("#FF5753","M1 9 V6 Q1 3 4 4.7 L12 11 L20 4.7 L23 9 L12 16 Z");
                    Draw("#FFD15C","M19 5.4 L20 4.7 Q23 3 23 6 V9 L19 12 Z");break;
                default:return Glyph("\uE774",22);
            }
            var box=new Viewbox {Width=host=="google.com"?22:27,Height=host=="google.com"?22:27,Child=canvas,VerticalAlignment=VerticalAlignment.Center};
            return box;
        }
    }
}

