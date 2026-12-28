using System;
using System.Net;
using System.Net.Sockets;
using System.IO;
using System.Diagnostics;
using System.Linq;
using System.Text;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Controls;
using System.Windows.Threading;
using Microsoft.Web.WebView2.Core;

namespace Vesper {
    partial class Browser {
        static string output=Path.GetFullPath(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,@"..\.build"));
        static string log=Path.Combine(output,"checks.txt");
        static void Report(string text)=>File.AppendAllText(log,text+Environment.NewLine);
        static void Check(bool value,string test) {
            if(!value)throw new Exception(test);
            Report("OK   "+test);
        }
        static async Task Wait(Func<bool> success,string label,int timeoutMs=12600) {
            var timer=Stopwatch.StartNew();
            while(!success() && timer.ElapsedMilliseconds<timeoutMs)await Task.Delay(70);
            Check(success(),label);
        }
        static readonly TaskCompletionSource<bool> requestA=new TaskCompletionSource<bool>(),
            requestB=new TaskCompletionSource<bool>(), release=new TaskCompletionSource<bool>(),
            stoppedRequest=new TaskCompletionSource<bool>();
        static async Task Serve(TcpListener server) {
            while(true) {
                var client=await server.AcceptTcpClientAsync();
                _=ServeClient(client);
            }
        }
        static async Task ServeClient(TcpClient client) {
            try {
                using(client)using(var stream=client.GetStream()) {
                    var reader=new StreamReader(stream);
                    var line=await reader.ReadLineAsync();
                    if(line==null)return;
                    while(!string.IsNullOrEmpty(await reader.ReadLineAsync())){}
                    string path=line.Split(' ').ElementAtOrDefault(1);
                    if(path=="/stop")stoppedRequest.TrySetResult(true);
                    if(path=="/holdA" || path=="/holdB") {
                        (path=="/holdA"?requestA:requestB).TrySetResult(true);
                        await release.Task;
                    }
                    string name=path=="/two"?"Second":path=="/holdB"?"B":"First";
                    bool icon=path=="/icon.png";
                    byte[] page;
                    if(icon) {
                        using(var bitmap=new System.Drawing.Bitmap(16,16))
                        using(var graphics=System.Drawing.Graphics.FromImage(bitmap))
                        using(var png=new MemoryStream()) {
                            graphics.Clear(System.Drawing.Color.Red);
                            bitmap.Save(png,System.Drawing.Imaging.ImageFormat.Png);
                            page=png.ToArray();
                        }
                    } else page=Encoding.UTF8.GetBytes("<!DOCTYPE html><title>"+name+"</title><link rel='icon' href='/icon.png'><h1>"+name+"</h1><a href='/two'>Next</a><input id='draft'>");
                    var header=Encoding.ASCII.GetBytes("HTTP/1.1 200 OK\r\nContent-Type: "+(icon?"image/png":"text/html")+"\r\nContent-Length: "+page.Length+"\r\nConnection: close\r\n\r\n");
                    await stream.WriteAsync(header,0,header.Length);
                    await stream.WriteAsync(page,0,page.Length);
                }
            } catch(IOException) {} catch(SocketException) {}
        }
        void TestProfiles() {
            Check(new[]{"mailto:user@example.test","tel:123","custom:secret","data:text/html,abc","https://a@b.example"}
                .All(x=>data.Resolve(x)==null),"DATA-01 reject explicit unsupported schemes and credentials before search");
            Check(data.Resolve("localhost:3000/x")=="http://localhost:3000/x" &&
                data.Resolve("127.docs.example")=="https://127.docs.example/" &&
                data.Resolve("127.0.0.1:8080")=="http://127.0.0.1:8080/" &&
                data.Resolve("example.org:8443")=="https://example.org:8443/" &&
                data.Resolve("site:example.org").Contains("google.com/search"),"ports and site searches");
            string path=Path.Combine(directory,"legacy.json");
            foreach(var suffix in new[]{"",",\"Shortcuts\":null",",\"Shortcuts\":[]"}) {
                File.WriteAllText(path,"{\"Tabs\":null,\"History\":null,\"Favorites\":[{\"Title\":\"test\",\"Url\":\"https://example.org/\"}],\"Notes\":\"note\""+suffix+"}");
                var p=Profile.Load(path);
                Check(p.Favorites.Count==1 && p.Notes=="note" && p.History.Count==0 && p.Tabs.Count==0 &&
                    p.Shortcuts!=null && !Directory.EnumerateFiles(directory,"legacy.json.bad-*").Any(),
                    "DATA-03 preserve notes and bookmark with "+(suffix==""?"missing shortcuts":suffix));
            }
            File.WriteAllText(path,"{broken");
            var fresh=Profile.Load(path);
            Check(fresh.History.Count==0 && File.ReadAllText(Directory.GetFiles(directory,"legacy.json.bad-*").Single())=="{broken",
                "corrupt profile preserved");
        }
        async Task TestPopup() {
            var parent=current;
            var other=Add("",false);
            int count=tabs.Count;
            var core=parent.Core;
            await core.CallDevToolsProtocolMethodAsync("Runtime.evaluate",
                "{\"userGesture\":false,\"expression\":\"window.open('/two');void 0\"}");
            await win.Dispatcher.InvokeAsync(()=>{},DispatcherPriority.ContextIdle);
            Check(tabs.Count==count && openingPopups.Count==0 && current==parent,"WEB-01 block unsolicited popups");
            await core.CallDevToolsProtocolMethodAsync("Runtime.evaluate",
                "{\"userGesture\":true,\"expression\":\"window.addEventListener('message',e=>{if(e.origin===location.origin)window.answer=e.data});window.open('/two');void 0\"}");
            await Wait(()=>tabs.Count==count+1 && current!=parent && !current.Loading && current.Title=="Second",
                "WEB-01 user popup opened in tab");
            var child=current.Core;
            Check(await child.ExecuteScriptAsync("!!window.opener")=="true" && !child.Settings.AreHostObjectsAllowed &&
                !child.Settings.IsWebMessageEnabled && !child.Settings.IsPasswordAutosaveEnabled,"WEB-01 opener with isolated host");
            await child.ExecuteScriptAsync("window.opener.postMessage('ok',location.origin)");
            var deadline=Stopwatch.StartNew();
            bool received=false;
            while(!received && deadline.ElapsedMilliseconds<3000) {
                received=await core.ExecuteScriptAsync("window.answer")=="\"ok\"";
                if(!received)await Task.Delay(30);
            }
            Check(received,"WEB-01 local postMessage delivered");
            bool requested=false;
            child.WindowCloseRequested+=(s,e)=>requested=true;
            _=child.ExecuteScriptAsync("window.close()");
            await Wait(()=>requested,"WEB-01 child requested close");
            Check(!closing && win.IsVisible,"WEB-01 host window stays open");
            await Wait(()=>tabs.Count==count && current==parent && !closing && win.IsVisible,
                "WEB-01 window.close returns to opener");
            Close(other);
        }
        async Task TestRace(string origin) {
            var t=Add(origin+"/one");
            await Wait(()=>t.Title=="First" && !t.Loading,"NAV-02 baseline");
            t.MediaRequests=new System.Collections.Generic.HashSet<string>{MediaKey(CoreWebView2PermissionKind.Microphone,t.Url)};
            bool cancelled=false;
            t.Core.NavigationCompleted+=(s,e)=>{if(!e.IsSuccess)cancelled=true;};
            Navigate(t,origin+"/holdA");
            await Wait(()=>requestA.Task.IsCompleted,"NAV-02 A received");
            Navigate(t,origin+"/holdB");
            await Wait(()=>requestB.Task.IsCompleted && cancelled,"NAV-02 B received and A cancelled");
            Check(t.Loading && !t.FailedNavigation && address.Text==origin+"/holdB" && t.Url==address.Text,
                "NAV-02 A cannot reset pending B");
            Check(t.Capture,"RAM-01 pending navigation retains document protection");
            release.TrySetResult(true);
            await Wait(()=>!t.Loading && t.Title=="B" && !t.FailedNavigation,"NAV-02 latest page wins");
            Check(!t.Capture,"RAM-01 a new document clears prior requests");
            Close(t);
        }
        static Button RemoveButton(DependencyObject node) {
            if(node is Button button && (string)button.Tag=="Remove")return button;
            for(int i=0;i<VisualTreeHelper.GetChildrenCount(node);i++) {
                var found=RemoveButton(VisualTreeHelper.GetChild(node,i));
                if(found!=null)return found;
            }
            return null;
        }
        async Task TestLibrary(string origin) {
            for(int i=0;i<=ClosedLimit;i++)Close(Add(origin+"/"+i,false));
            Check(closed.Count==ClosedLimit && closed.Peek().Url==origin+"/"+ClosedLimit && closed.Last().Url==origin+"/1",
                "RAM-02 retain newest closed tabs only");
            data.History=Enumerable.Range(1,300).Select(i=>new Link("Page "+i,origin+"/"+i)).ToList();
            var timer=Stopwatch.StartNew();
            Library(true);win.UpdateLayout();
            long layout=timer.ElapsedMilliseconds;
            var list=(ListBox)Get<Border>("LibrarySlot").Child;
            var filter=Row("Body").Children.OfType<TextBox>().Single();
            Check(list.Items.Count==300 && list.ItemContainerGenerator.ContainerFromIndex(0)!=null &&
                list.ItemContainerGenerator.ContainerFromIndex(299)==null,"PERF-02 virtualized 300 rows, layout "+layout+" ms");
            timer.Restart();
            filter.Text="p";
            await win.Dispatcher.InvokeAsync(()=>{},DispatcherPriority.ContextIdle);
            win.UpdateLayout();
            Check(list.Items.Count==300 && list.Items.Filter!=null,"PERF-02 filter 300 rows including deferred layout "+timer.ElapsedMilliseconds+" ms");
            filter.Text="page 30";filter.Text="page 300";
            await win.Dispatcher.InvokeAsync(()=>{},DispatcherPriority.ContextIdle);
            Check(list.Items.Count==1,"PERF-02 apply latest search");
            data.History=data.History.Take(1).ToList();
            Library(true);win.UpdateLayout();
            var remove=RemoveButton(Get<Border>("LibrarySlot"));
            Check(remove!=null,"DATA-02 last row has remove button");
            remove.RaiseEvent(new RoutedEventArgs(Button.ClickEvent));
            Check(data.History.Count==0 && closed.Count>0 && Row("Body").Children.OfType<Button>().Any(b=>
                (b.Content as TextBlock)?.Text=="Clear recently closed tabs"),"DATA-02 closed tabs clearable when history is empty");
            var clear=Row("Body").Children.OfType<Button>().Single(b=>(b.Content as TextBlock)?.Text=="Clear recently closed tabs");
            clear.RaiseEvent(new RoutedEventArgs(Button.ClickEvent));
            Check(Get<TextBlock>("Section").Text=="Clear history?" && closed.Count>0,"English confirmation before clearing history");
            Row("Body").Children.OfType<Button>().Single(b=>(b.Content as TextBlock)?.Text=="Clear").RaiseEvent(new RoutedEventArgs(Button.ClickEvent));
            Check(closed.Count==0 && data.History.Count==0 && data.Favorites.Count==1,"DATA-02 clearing removes reopen stack, keeps bookmarks");
            Dismiss();
        }
        void Picture(string name) {
            win.UpdateLayout();
            var root=Get<Grid>("Root");
            var render=new RenderTargetBitmap((int)root.ActualWidth,(int)root.ActualHeight,96,96,PixelFormats.Pbgra32);
            render.Render(root);
            var png=new PngBitmapEncoder();
            png.Frames.Add(BitmapFrame.Create(render));
            using(var f=File.Create(Path.Combine(output,name+".png")))png.Save(f);
        }
        void EyePicture(string name,double lid) {
            portrait.Pose(.8,lid);
            win.UpdateLayout();
            var v=new DrawingVisual();
            using(var d=v.RenderOpen()){
                var sky=Get<Image>("Sky");
                double scale=sky.Width/1672;
                var rect=new Rect(Canvas.GetLeft(sky)+1155*scale,Canvas.GetTop(sky)+278*scale,130*scale,104*scale);
                var brush=new VisualBrush(Get<Canvas>("Scene")) { ViewboxUnits=BrushMappingMode.Absolute,Viewbox=rect,Stretch=Stretch.Fill };
                d.DrawRectangle(brush,null,new Rect(0,0,650,520));
            }
            var render=new RenderTargetBitmap(650,520,96,96,PixelFormats.Pbgra32);
            render.Render(v);
            var png=new PngBitmapEncoder();
            png.Frames.Add(BitmapFrame.Create(render));
            using(var f=File.Create(Path.Combine(output,name+".png")))png.Save(f);
        }
        static int Verify() {
            File.WriteAllText(log,"");
            try {
                var timer=Stopwatch.StartNew();
                var app=new Application { ShutdownMode=ShutdownMode.OnExplicitShutdown };
                app.DispatcherUnhandledException+=(s,e)=>{Report(e.Exception.ToString());e.Handled=true;app.Shutdown(1);};
                string temp=Path.Combine(output,"test-"+Guid.NewGuid().ToString("N"));
                var b=new Browser(temp);
                b.win.ShowActivated=false;
                b.win.ContentRendered+=async(s,e)=>{
                    if(b.win.Tag!=null)return;
                    b.win.Tag=true;
                    try {
                        Report("First render "+timer.ElapsedMilliseconds+" ms, process working set "+Process.GetCurrentProcess().WorkingSet64/1048576+" MiB");
                        await b.Tests();
                        b.win.Close();
                        await Wait(()=>!b.win.IsVisible && b.closing,"close first window and flush profile");
                        var second=new Browser(temp);
                        second.win.ShowActivated=false;
                        second.win.Show();
                        await Task.Delay(350);
                        Check(second.tabs.Count==3 && second.current.Url=="" && second.tabs.All(t=>t.View==null),"session restored with two web tabs still unloaded");
                        Check(second.data.Favorites.Count==1 && second.data.Notes=="Hello","saved notes and bookmarks");
                        second.Select(second.tabs[0]);
                        await Wait(()=>second.current.Title=="First" && !second.current.Loading && second.current.Core!=null,"restored tab loads on demand");
                        second.win.Close();
                        await Wait(()=>!second.win.IsVisible && second.closing,"close restored window and flush profile");
                        var third=new Browser(temp);
                        third.win.ShowActivated=false;
                        third.win.Show();
                        await Wait(()=>third.current!=null && third.current.Url!="","active web tab restored");
                        Check(third.Get<Image>("Sky").Source==null,"defer wallpaper on restored website");
                        third.Add();
                        Check(third.Get<Image>("Sky").Source!=null,"decode wallpaper on first home");
                        third.win.Close();
                        await Wait(()=>!third.win.IsVisible && third.closing,"close with deferred tabs");
                        app.Shutdown(0);
                    } catch(Exception ex) {Report(ex.ToString());app.Shutdown(1);}
                };
                return app.Run(b.win);
            } catch(Exception ex){Report(ex.ToString());return 1;}
        }
        async Task Tests() {
            Check(current.Url=="" && current.View==null,"native home");
            Check(current.Title=="New tab" && Get<TextBlock>("Hint").Text=="Search or enter a web address"
                && Get<TextBlock>("Placeholder").Text=="Search with Google or enter a web address"
                && System.Globalization.CultureInfo.CurrentUICulture.Name=="en-US" &&
                System.Text.RegularExpressions.Regex.IsMatch(Get<TextBlock>("Date").Text,"^[A-Za-z]+, [A-Za-z]+ [0-9]+$"),"English startup, address hints and date");
            var legacy=Add("",false,"Legacy blank title");
            Check(legacy.Title=="New tab","replace old default blank tab titles");
            Close(legacy);
            Check(data.Resolve("example.org")=="https://example.org/" && data.Resolve("\u043a\u0456\u0442 \u0444\u043e\u0442\u043e").Contains("google.com/search"),"address and Unicode search");
            Check(data.Resolve("file:///C:/") == null && !Profile.Web("javascript:1") && !Profile.Web("https://a@b.example"),"reject file, script and userinfo");
            TestProfiles();
            data.Motion=true;Animate();
            await Task.Delay(400);
            Check(win.Title=="Vesper" && portrait.Running && !skyTimer.IsEnabled && particles.Children.Count==58,"constant window title and active snow without meteor timer");
            Check(Portrait.Blink(.1)==1 && Portrait.Blink(.25)==0 && Portrait.Blink(.04)>.4,"blink timing");
            Picture("home");
            double originalHeight=win.Height;
            win.Height=originalHeight>600?520:originalHeight+80;
            win.UpdateLayout();
            Check(Math.Abs(particleHeight*particleScale.ScaleY-Get<Canvas>("Stars").ActualHeight)<1 &&
                Math.Abs(particleScale.ScaleY-1)>.01 && Math.Abs(dotScale.ScaleY*particleScale.ScaleY-1)<.001,
                "UI-05 particle coverage tracks resize while dot size stays fixed");
            win.Height=originalHeight;
            ToggleMotion();
            Check(!skyTimer.IsEnabled && !portrait.Running && !Transitions && particles.Children.Count==0,"global pause");
            ToggleMotion();
            await Wait(()=>standby!=null,"standby allocated");
            win.WindowState=WindowState.Minimized;
            Check(!portrait.Running && !skyTimer.IsEnabled && particles.Children.Count==0,"no motion while minimized");
            Check(standby==null && !warmTimer.IsEnabled && !standbyExpiry.IsEnabled,"RAM-02 release on minimize");
            win.WindowState=WindowState.Normal;
            Check(portrait.Running,"portrait resumes");
            var home=current;
            query.Text="draft";
            var next=Add();
            Check(query.Text=="","UI-01 empty new tab");
            query.Text="another draft";Select(home);
            Check(query.Text=="draft","UI-01 restore per-tab draft");
            Close(next);query.Clear();
            for(int i=0;i<20;i++) Add();
            await Task.Delay(160);
            Check(tabs.Count==21 && Get<Grid>("Views").Children.Count<=1,"21 tabs share one standby");
            var scroll=Get<ScrollViewer>("TabScroll");
            data.Theme=2;ApplyTheme();Picture("light");
            Check(scroll.ScrollableWidth<1 && tabs.All(t=>t.Caption.Visibility==Visibility.Collapsed &&
                t.Icon.IsVisible && t.Icon.ActualWidth>=15 && t.CloseButton.Visibility==Visibility.Collapsed),"21 icon-only tabs fit");
            Check(glass.Color.R>230 && query.Foreground==TextInk && TextInk.Color.R<50 &&
                ((Button)Row("BottomLeft").Children[0]).Background==glass,"light home controls and icons");
            data.Theme=1;ApplyTheme();Picture("black");
            Check(glass.Color.R<20 && TextInk.Color.R>225 && surface.Color.R<15,"black home and chrome");
            data.Theme=0;ApplyTheme();
            while(tabs.Count<80)Add("",false);
            win.UpdateLayout();
            Check(scroll.ScrollableWidth<1 && tabs.Last().Icon.ActualWidth>0,"80 tabs fit in strip");
            foreach(var tab in tabs.Skip(1).ToArray())Close(tab);
            win.UpdateLayout();
            Check(current.Caption.IsVisible && current.CloseButton.IsVisible,"full title and close restored");
            Settings();await Task.Delay(320);Picture("settings");
            Check(Row("Strip").Children.Count==1 && Get<Grid>("Interface").Effect is System.Windows.Media.Effects.BlurEffect && !portrait.Running,"native-resolution modal blur");
            AnimationSettings();await Task.Delay(70);
            Check(preferences && Get<Border>("Dialog").IsVisible && prefs.HasAnimatedProperties,"animated category change");
            Get<TextBox>("Filter").Text="memory";
            Check(section==3,"settings filter");
            Get<TextBox>("Filter").Text="Accent color";
            Check(section==0,"UI-03 exact accent title");
            Get<TextBox>("Filter").Text="Close tab";
            Check(section==4,"UI-03 exact shortcut title");
            Get<TextBox>("Filter").Clear();
            var accent=data.AccentHex;
            data.AccentHex="#00F000";ApplyTheme();
            Check(contrast.Color.R<60 && contrast.Color.G<60 && contrast.Color.B<60,"UI-04 dark ink on bright green accent");
            data.AccentHex=accent;
            data.Theme=2;ApplyTheme();OpenPreferences(0);
            win.Width=820;win.Height=540;await Task.Delay(220);Picture("compact");
            SwitchWall(1);Check(!portrait.Mist,"original wallpaper");
            HidePreferences();
            Check(skyTimer.IsEnabled && particles.Children.Count==21,"meteor timer and stars on night wallpaper");
            Settings();
            var twoFrames=new byte[]{
                71,73,70,56,57,97,1,0,1,0,128,0,0,0,0,0,255,255,255,
                33,255,11,78,69,84,83,67,65,80,69,50,46,48,3,1,0,0,0,
                33,249,4,0,10,0,0,0,44,0,0,0,0,1,0,1,0,0,2,2,68,1,0,
                33,249,4,0,10,0,0,0,44,0,0,0,0,1,0,1,0,0,2,2,76,1,0,59};
            ReadCustom(twoFrames,".gif",true);WallChanged();HidePreferences();
            await Task.Delay(200);Check(gif.Playing && !portrait.Running,"custom animated GIF");
            Settings();Check(!gif.Playing,"GIF paused");
            using(var stream=Asset("night.png")){var png=new MemoryStream();stream.CopyTo(png);ReadCustom(png.ToArray(),".png",true);}
            Check(HasCustom && gif==null,"PNG replaces GIF");
            data.Theme=0;ApplyTheme();SwitchWall(0);HidePreferences();
            Notes();data.Notes="Hello";Dismiss();
            var server=new TcpListener(IPAddress.Loopback,0);
            server.Start();
            var serving=Serve(server);
            string origin="http://127.0.0.1:"+((IPEndPoint)server.LocalEndpoint).Port;
            var a=current;
            data.LowMemory=true;DiscardStandby();
            Navigate(a,origin+"/stop");
            Check(a.Loading && a.Core==null,"NAV-01 controller initializing");
            Refresh();
            Check(!a.Loading && a.View==null && a.Url=="","NAV-01 stop pending initialization");
            data.LowMemory=false;
            var expiry=standbyExpiry.Interval;
            standbyExpiry.Interval=TimeSpan.FromMilliseconds(350);
            WarmSoon();
            await Wait(()=>standby!=null,"RAM-02 fresh standby");
            await Wait(()=>standby==null && !standbyExpiry.IsEnabled,"RAM-02 expire unused standby");
            standbyExpiry.Interval=expiry;
            query.Text=origin+"/one";Submit(query);
            await Wait(()=>!a.Loading && a.Title=="First","first page loaded",25000);
            Check(!a.Core.Settings.AreHostObjectsAllowed && !a.Core.Settings.IsWebMessageEnabled &&
                !a.Core.Settings.IsPasswordAutosaveEnabled,"WebView2 protections applied before navigation");
            await Wait(()=>a.Favicon!=null && a.Icon.Content==a.Favicon,"site favicon displayed in the tab");
            Check(!stoppedRequest.Task.IsCompleted,"NAV-01 cancelled request never reached server");
            Settings();Check(a.View.Visibility==Visibility.Collapsed && preferences,"settings above site");HidePreferences();
            Check(win.Title=="Vesper" && a.Caption.Text=="First" && !portrait.Running && !skyTimer.IsEnabled && particles.Children.Count==0,"only the tab label changes on site, animation stopped");
            Bookmark();
            await TestPopup();
            address.Text=origin+"/two";Submit(address);
            await Wait(()=>!a.Loading && a.Title=="Second" && a.Core.CanGoBack,"second page and history");
            a.Core.GoBack();
            await Wait(()=>a.Title=="First" && a.Core.CanGoForward && !a.Loading,"back / forward state");
            await a.Core.ExecuteScriptAsync("document.querySelector('#draft').value='retained'");
            var b=Add(origin+"/two");
            await Wait(()=>b.Title=="Second"&&!b.Loading,"new tab");
            Check(a.View.Visibility==Visibility.Collapsed,"background view hidden");
            Check(a.Core.MemoryUsageTargetLevel==CoreWebView2MemoryUsageTargetLevel.Low,"hidden tab lower memory target");
            a.LastActive=DateTime.UtcNow.AddMinutes(-6);
            var profile=a.Core.Profile;
            var camera=CoreWebView2PermissionKind.Camera;
            await profile.SetPermissionStateAsync(camera,origin,CoreWebView2PermissionState.Allow);
            a.MediaRequests=new System.Collections.Generic.HashSet<string>{MediaKey(camera,a.Url)};
            SleepTabs();
            await Wait(()=>!a.Suspending,"RAM-01 permissions checked");
            Check(a.Capture && !a.Core.IsSuspended,"RAM-01 permission grant protects potential call");
            await profile.SetPermissionStateAsync(camera,origin,CoreWebView2PermissionState.Deny);
            SleepTabs();
            await Wait(()=>a.Core.IsSuspended,"WebView2 confirms suspension");
            Check(!a.Capture,"RAM-01 denied camera no longer blocks sleep");
            await profile.SetPermissionStateAsync(camera,origin,CoreWebView2PermissionState.Default);
            Select(a);
            await Wait(()=>!a.Core.IsSuspended,"resume");
            Check(a.Core.MemoryUsageTargetLevel==CoreWebView2MemoryUsageTargetLevel.Normal,"active memory target restored");
            Check(await a.Core.ExecuteScriptAsync("document.querySelector('#draft').value")=="\"retained\"","draft preserved after waking");
            Library(true);
            Check(data.History.Count==2,"history deduplicated");
            Dismiss();
            var transient=Add(origin+"/two");
            Close(transient);
            Check(tabs.Count==2 && transient.View==null,"dispose during startup");
            await TestRace(origin);
            var blank=Add();
            Downloads();
            Check(current==blank && drawerOpen && Get<TextBlock>("Section").Text=="Downloads","UI-02 downloads keep home selected");
            HideDrawer(true);
            Select(a);
            await TestLibrary(origin);
            Select(blank);
            data.Notes="pending";
            SaveInBackground();
            data.Notes="Hello";
            Save();
            Check(Profile.Load(file).Tabs.Count==3,"persisted 3 tabs");
            Check(Profile.Load(file).Notes=="Hello","final save supersedes worker snapshot");
            if(Environment.GetEnvironmentVariable("VESPER_NETWORK_TEST")=="1") {
                var remote=Add("https://example.org/");
                await Wait(()=>remote.Title=="Example Domain" && !remote.Loading,"public HTTPS website");
                Close(remote);
            }
        }
    }
}
