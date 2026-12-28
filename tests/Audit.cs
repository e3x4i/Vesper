using System;
using System.IO;
using System.Diagnostics;
using System.Globalization;
using System.Linq;
using System.Collections.Generic;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Threading;
using Microsoft.Web.WebView2.Core;

namespace Vesper {
partial class Browser {
    static string mode=Environment.GetEnvironmentVariable("AUDIT_MODE");
    static string dir=Environment.GetEnvironmentVariable("AUDIT_PATH");
    static string logFile=Environment.GetEnvironmentVariable("AUDIT_LOG");
    static Stopwatch watch=Stopwatch.StartNew();
    static long Now=>watch.ElapsedMilliseconds;
    static void Log(string txt){File.AppendAllText(logFile,mode+" "+Now+" "+txt+"\r\n");}
    static long requestMark;
    static async Task Server(TcpListener l) {
        while(true) {
            var c=await l.AcceptTcpClientAsync();
            _=Task.Run(async()=>{
                try{
                    using(c)using(var st=c.GetStream()){
                        var r=new StreamReader(st);var req=await r.ReadLineAsync();
                        if(req==null)return;
                        while(!string.IsNullOrEmpty(await r.ReadLineAsync())){}
                        var name=req.Split(' ')[1].Trim('/');
                        if(name=="one")Interlocked.Exchange(ref requestMark,Now);
                        var html="<title>"+name+"</title><input id='draft'><p>Test</p>";
                        var bytes=Encoding.ASCII.GetBytes("HTTP/1.1 200 OK\r\nContent-Length: "+html.Length+"\r\nContent-Type: text/html\r\nConnection: close\r\n\r\n"+html);
                        await st.WriteAsync(bytes,0,bytes.Length);
                    }
                }catch(IOException){}catch(SocketException){}
            });
        }
    }
    static async Task Until(Func<bool> ok,int ms=25000){
        var start=Now;
        while(!ok()){if(Now-start>ms)throw new TimeoutException();await Task.Delay(5);}
    }
    static int Verify() {
        try{
            var root=Path.GetFullPath(".build")+Path.DirectorySeparatorChar;
            if(!Path.GetFullPath(dir).StartsWith(root,StringComparison.OrdinalIgnoreCase) ||
               !Path.GetFullPath(logFile).StartsWith(root,StringComparison.OrdinalIgnoreCase))return 1;
            var app=new Application{ShutdownMode=ShutdownMode.OnExplicitShutdown};
            var l=new TcpListener(IPAddress.Loopback,0);l.Start();
            _=Task.Run(()=>Server(l));
            Directory.CreateDirectory(dir);
            var p=new Profile{LowMemory=mode=="low"||mode.StartsWith("off"),Restore=false,Motion=true};
            p.Save(Path.Combine(dir,"profile.json"));
            var b=new Browser(dir);b.win.ShowActivated=false;
            b.win.ContentRendered+=async(s,e)=>{
                if(b.win.Tag!=null)return;b.win.Tag=true;
                Log("render");
                try{
                    await b.Trial("http://127.0.0.1:"+((IPEndPoint)l.LocalEndpoint).Port+"/");
                    b.win.Close();app.Shutdown(0);
                } catch(Exception ex){Log("FAIL "+ex);app.Shutdown(1);}
            };
            return app.Run(b.win);
        }catch(Exception e){Log("ERROR "+e);return 1;}
    }
    void Memory(string phase) {
        var ids=new List<int>();
        var renderers=new HashSet<int>();
        if(environment!=null && environment.Status==TaskStatus.RanToCompletion){
            var processes=environment.Result.GetProcessInfos();
            ids=processes.Select(p=>p.ProcessId).Distinct().ToList();
            foreach(var proc in processes)
                if(proc.Kind==CoreWebView2ProcessKind.Renderer)renderers.Add(proc.ProcessId);
        }
        long rendererWS=0, rendererBytes=0;
        int me=Process.GetCurrentProcess().Id;
        long w=0,p=0,h=0,hp=0;int count=0,missing=0;
        var category=new PerformanceCounterCategory("Process");
        var table=category.ReadCategory();
        var pid=table["ID Process"];var pws=table["Working Set - Private"];var ws=table["Working Set"];
        foreach(string key in pid.Keys){
            int id=(int)pid[key].Sample.RawValue;
            if(id==me){h=ws[key].Sample.RawValue;hp=pws[key].Sample.RawValue;}
            else if(ids.Contains(id)){
                count++;w+=ws[key].Sample.RawValue;p+=pws[key].Sample.RawValue;
                if(renderers.Contains(id)) {
                    rendererWS+=pws[key].Sample.RawValue;
                    rendererBytes+=table["Private Bytes"][key].Sample.RawValue;
                }
            }
        }
        missing=ids.Count-count;
        if(missing!=0 || hp<=0)throw new Exception("Incomplete memory counters");
        Log(string.Format(CultureInfo.InvariantCulture,"mem {0} tabs={1} core={2} asleep={3} reserve={4} procs={5} missing={6} hostWS={7:F1} hostPrivateWS={8:F1} webWS={9:F1} webPrivateWS={10:F1} totalPrivateWS={11:F1} rendererPrivateWS={12:F1} rendererPrivateBytes={13:F1}",
          phase,tabs.Count,tabs.Count(t=>t.Core!=null),tabs.Count(t=>t.Core?.IsSuspended==true),standby!=null,count,missing,h/1048576d,hp/1048576d,w/1048576d,p/1048576d,(p+hp)/1048576d,rendererWS/1048576d,rendererBytes/1048576d));
    }
    async Task Trial(string origin) {
        long render=Now;
        bool control=mode=="control";
        bool measureMemory=mode=="ram"||control;
        if(measureMemory)maintenance.Stop(); // Only the experiment may trigger suspension.
        if(mode=="low"||measureMemory){
            if(measureMemory)await Until(()=>standbyReady?.Status==TaskStatus.RanToCompletion);
            await Task.Delay(1300);
            Memory("home");
            if(mode=="low")return;
        }else if(!mode.StartsWith("now"))await Task.Delay(1650);
        bool ready=standbyReady?.Status==TaskStatus.RanToCompletion;
        query.Text=origin+"one";
        var start=Now;Submit(query);
        await Until(()=>environment!=null && environment.IsCompleted);
        long env=Now;
        await Until(()=>current.Core!=null || current.Error!=null);
        long init=Now;
        await Until(()=>!current.Loading && current.Title=="one");
        long end=Now, request=Interlocked.Read(ref requestMark);
        if(request<start || current.FailedNavigation)throw new Exception("Initial navigation failed");
        Log("requestMs="+(request-start)+" afterResponseStartMs="+(end-request));
        Log("first readyAtEnter="+ready+" before="+(start-render)+" env="+(env-start)+" initMore="+(init-env)+" navMore="+(end-init)+" total="+(end-start)+" runtime="+environment.Result.BrowserVersionString);
        if(!measureMemory)return;
        await Task.Delay(1100);Memory("one");
        for(int round=1;round<=2;round++) {
            int max=round==1?20:10;
            for(int i=2;i<=max;i++){
                string name="tab"+i;
                var t=Add(origin+name);await Until(()=>t.Title==name && !t.Loading);
                if(i==10||i==20){await Task.Delay(1200);Memory("loaded"+i+"-r"+round);}
            }
            if(round==1){
                foreach(var tab in tabs.Where(t=>t!=current))tab.LastActive=DateTime.UtcNow.AddMinutes(-6);
                if(!control) {
                    SleepTabs();
                    await Until(()=>tabs.Count(t=>t.Core.IsSuspended)==19,15000);
                }
                await Task.Delay(3200);Memory(control?"awake":"asleep");
                await Task.Delay(7500);Memory("after11s");
                if(control) {
                    if(tabs.Any(t=>t.Core.IsSuspended))throw new Exception("Unexpected suspension");
                    return;
                }
                var a=Now;Select(tabs[0]);await Until(()=>!current.Core.IsSuspended);
                await current.Core.ExecuteScriptAsync("document.title");
                Log("wakeToScript="+(Now-a));
            }
            foreach(var tab in tabs.Skip(1).ToArray())Close(tab);
            await Task.Delay(2700);Memory("backToOne-r"+round);
        }
        Home();await Until(()=>standbyReady?.Status==TaskStatus.RanToCompletion);
        await Task.Delay(2000);Memory("homeAgain");
        data.LowMemory=true;DiscardStandby();
        await Task.Delay(3000);Memory("discarded");
    }
}
}

