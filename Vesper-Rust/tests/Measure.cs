using System;
using System.IO;
using System.Diagnostics;
using System.Linq;
using System.Net;
using System.Net.Sockets;
using System.Threading.Tasks;
using System.Collections.Generic;
using System.Text;
using System.Windows;
#if !EDGE
using CefSharp;
#endif

namespace Vesper {
    partial class Browser {
#if EDGE
        const string Engine="WebView2";
        static bool Sleeping(Tab t)=>t.Core?.IsSuspended==true;
        static Task<string> Script(Tab t,string code)=>t.Core.ExecuteScriptAsync(code);
#else
        const string Engine="CEF";
        static bool Sleeping(Tab t)=>t.Asleep;
        static async Task<string> Script(Tab t,string code) {
            var result=await t.View.EvaluateScriptAsync(code);
            if(!result.Success)throw new Exception("Script failed: "+result.Message);
            return result.Result?.ToString()??"";
        }
#endif
        static Stopwatch elapsed=Stopwatch.StartNew();
        static long Now=>elapsed.ElapsedMilliseconds;
        static readonly string run=Environment.GetEnvironmentVariable("VESPER_TRIAL")??"smoke";
        static long SinceLaunch=>DateTimeOffset.UtcNow.ToUnixTimeMilliseconds()-long.Parse(Environment.GetEnvironmentVariable("VR_START"));
        static string journal;
        static readonly List<string> output=new List<string>();
        static void Log(string line){output.Add(Engine+" "+run+" "+line);}
        static int Verify(){
            var root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"VesperBench","Compare");
            Directory.CreateDirectory(root);
            journal=Environment.GetEnvironmentVariable("VR_LOG");
            if(run=="smoke")File.WriteAllText(journal,"");
            try {
                var app=new Application{ShutdownMode=ShutdownMode.OnExplicitShutdown};
                app.DispatcherUnhandledException+=(o,e)=>{File.AppendAllText(journal,"FAIL "+e.Exception);e.Handled=true;app.Shutdown(1);};
                var testDir=Path.Combine(root,Engine+"-"+Guid.NewGuid().ToString("N"));
                var b=new Browser(testDir);
                b.win.ShowActivated=false;
                b.win.ContentRendered+=async(s,e)=>{
                    if(b.win.Tag!=null)return;
                    b.win.Tag=true;
                    try{
                        Log("render="+SinceLaunch+" internal="+Now);
                        await b.Experiment(Environment.GetEnvironmentVariable("VR_URL"));
                        b.win.Close();
                        await Until(()=>!b.win.IsVisible,"exit",4000);
                        Log("OK");File.AppendAllLines(journal,output);app.Shutdown(0);
                    }catch(Exception ex){Log("FAIL "+ex);File.AppendAllLines(journal,output);app.Shutdown(1);}
                };
                return app.Run(b.win);
            }catch(Exception ex){File.AppendAllText(journal,"FAIL "+ex);return 1;}
        }
        static async Task Until(Func<bool> ok,string reason,int limit=20000){
            long start=Now;
            while(!ok()){
                if(Now-start>limit)throw new TimeoutException(reason);
                await Task.Delay(5);
            }
        }
        async Task SampleUsage(string state){
            var signal=Environment.GetEnvironmentVariable("VR_SIGNAL");
            File.WriteAllText(signal+".part",$"state={state} tabs={tabs.Count} asleep={tabs.Count(Sleeping)}");
            File.Move(signal+".part",signal);
            await Until(()=>!File.Exists(signal),"observer",30000);
        }
        async Task Experiment(string origin){
            maintenance.Stop();
            if(run.StartsWith("warm"))await Task.Delay(1650);
            var start=Now;
            query.Text=origin+"1";Submit(query);
            async Task Loaded(int i){
                try{await Until(()=>!current.Loading && current.Title=="p"+i && current.Error==null,"load page "+i);}
                catch{Log("status "+current.Title+" loading="+current.Loading+" err="+current.Error+" url="+current.Url);throw;}
            }
            await Loaded(1);
            Log("first="+(Now-start)+" overall="+SinceLaunch);
            if(run=="smoke"){
                Settings(); HidePreferences();
                if(data.Resolve("file:///C:/")!=null||data.Resolve("mailto:test@example.org")!=null)throw new Exception("scheme");
                Bookmark();
                if(!data.Favorites.Any(f=>f.Url==current.Url))throw new Exception("bookmark");
                data.Theme=2;ApplyTheme();data.Theme=0;ApplyTheme();
                Log("home, address, local page, settings, themes, bookmark and schemes OK");
            }
            if(run!="load" && run!="smoke")return;
            if(run=="load")await SampleUsage("one");
            var first=current;
            await Script(first,"document.querySelector('#draft').value='preserved'");
            int max=run=="smoke"?3:50;
            var times=new List<long>();
            for(int i=2;i<=max;i++){
                Add();
                await Task.Delay(350);
                query.Text=origin+i;
                start=Now;Submit(query);await Loaded(i);
                times.Add(Now-start);
                if(i==10||i==20||i==50)await SampleUsage("open"+i);
            }
            Log("next="+string.Join(",",times));
            foreach(var t in tabs.Where(x=>x!=current))t.LastActive=DateTime.UtcNow.AddMinutes(-6);
            SleepTabs();
            await Until(()=>tabs.Count(Sleeping)==max-1,"sleep",30000);
            if(run=="load")await SampleUsage("sleep");
            start=Now;Select(first);
            await Until(()=>!Sleeping(first),"wake");
            var value=await Script(first,"document.querySelector('#draft').value");
            if(value.Trim('"')!="preserved")throw new Exception("form lost");
            Log("wake="+(Now-start)+" form=preserved");
            foreach(var t in tabs.Skip(1).ToArray())Close(t);
            if(run=="load")await SampleUsage("backToOne");
            Home();
            if(current.View!=null || current.Url!="")throw new Exception("home");
        }
    }
}
