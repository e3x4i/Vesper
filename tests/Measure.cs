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
        static string journal;
        static readonly List<string> output=new List<string>();
        static void Log(string line){output.Add(Engine+" "+run+" "+line);}
        static async Task Serve(TcpListener server){
            while(true){
                var client=await server.AcceptTcpClientAsync();
                _=Task.Run(async ()=>{
                    using(client)try{
                        var stream=client.GetStream();
                        var reader=new StreamReader(stream);
                        string first=await reader.ReadLineAsync();
                        if(first==null)return;
                        while(!string.IsNullOrEmpty(await reader.ReadLineAsync())){}
                        var name=first.Split(' ')[1].Trim('/');
                        if(!name.StartsWith("p")||!int.TryParse(name.Substring(1),out var n))name="other";
                        var html="<!doctype html><title>"+name+"</title><h1>Vesper</h1><input id='draft'><a href='/p2'>Next</a>";
                        var bytes=Encoding.ASCII.GetBytes("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nConnection: close\r\nContent-Length: "+html.Length+"\r\n\r\n"+html);
                        await stream.WriteAsync(bytes,0,bytes.Length);
                    }catch(IOException){}catch(SocketException){}
                });
            }
        }
        static int Verify(){
            var root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"VesperBench","Compare");
            Directory.CreateDirectory(root);
            journal=run=="smoke"?Path.GetFullPath(".build/checks.txt"):Path.Combine(root,"results.txt");
            if(run=="smoke")File.WriteAllText(journal,"");
            try {
                var app=new Application{ShutdownMode=ShutdownMode.OnExplicitShutdown};
                app.DispatcherUnhandledException+=(o,e)=>{File.AppendAllText(journal,"FAIL "+e.Exception);e.Handled=true;app.Shutdown(1);};
                var listener=new TcpListener(IPAddress.Loopback,0);listener.Start();
                _=Task.Run(()=>Serve(listener));
                var testDir=Path.Combine(root,Engine+"-"+Guid.NewGuid().ToString("N"));
                var b=new Browser(testDir);
                b.win.ShowActivated=false;
                b.win.ContentRendered+=async(s,e)=>{
                    if(b.win.Tag!=null)return;
                    b.win.Tag=true;
                    try{
                        Log("render="+Now);
                        await b.Experiment("http://127.0.0.1:"+((IPEndPoint)listener.LocalEndpoint).Port+"/p");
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
        class Sample {
            public long ram,cpu,wall;
            public int count;
            public Dictionary<string,CounterSample> gpu=new Dictionary<string,CounterSample>();
        }
        static Sample Read(int me){
            var table=new PerformanceCounterCategory("Process").ReadCategory();
            var pid=table["ID Process"];var parent=table["Creating Process ID"];
            var ids=new HashSet<int>{me};int size;
            do {
                size=ids.Count;
                foreach(string key in pid.Keys){
                    int id=(int)pid[key].Sample.RawValue;
                    if(id>0 && ids.Contains((int)parent[key].Sample.RawValue))ids.Add(id);
                }
            }while(size!=ids.Count);
            var stats=new Sample{wall=Stopwatch.GetTimestamp()};
            foreach(string key in pid.Keys){
                if(!ids.Contains((int)pid[key].Sample.RawValue))continue;
                stats.count++;
                stats.ram+=table["Working Set - Private"][key].Sample.RawValue;
                stats.cpu+=table["% Processor Time"][key].Sample.RawValue;
            }
            try{
                var gpu=new PerformanceCounterCategory("GPU Engine").ReadCategory()["Utilization Percentage"];
                foreach(string key in gpu.Keys){
                    var parts=key.Split('_');
                    if(parts.Length>3 && int.TryParse(parts[1],out int id) && ids.Contains(id))stats.gpu[key]=gpu[key].Sample;
                }
            }catch(InvalidOperationException){}
            return stats;
        }
        async Task SampleUsage(string state){
            int me=Process.GetCurrentProcess().Id;
            await Task.Delay(1200);
            var a=await Task.Run(()=>Read(me));await Task.Delay(3000);
            var b=await Task.Run(()=>Read(me));
            double seconds=(b.wall-a.wall)/(double)Stopwatch.Frequency;
            double cpu=(b.cpu-a.cpu)/100000.0/seconds/Environment.ProcessorCount;
            var engines=a.gpu.Keys.Where(k=>b.gpu.ContainsKey(k)).GroupBy(k=>k.Substring(k.IndexOf("_luid",StringComparison.OrdinalIgnoreCase)));
            var usage=engines.Select(g=>g.Sum(k=>CounterSample.Calculate(a.gpu[k],b.gpu[k]))).DefaultIfEmpty(-1).Max();
            Log(string.Format("state={0} tabs={1} asleep={2} processes={3} ram={4:F1} cpu={5} gpu={6}",state,tabs.Count,tabs.Count(Sleeping),b.count,b.ram/1048576.0,
                cpu>=0 && a.count==b.count?cpu.ToString("F2"):"n/a",usage>=0?usage.ToString("F2"):"n/a"));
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
            Log("first="+(Now-start)+" overall="+Now);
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
