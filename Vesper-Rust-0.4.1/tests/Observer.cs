using System;
using System.IO;
using System.Diagnostics;
using System.Linq;
using System.Net;
using System.Net.Sockets;
using System.Threading.Tasks;
using System.Collections.Generic;
using System.Text;
class Observer {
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
        class Sample {
            public long ram,cpu,wall,commit,host,webCommit;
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
                long bytes=table["Private Bytes"][key].Sample.RawValue;
                stats.commit+=bytes;
                if(pid[key].Sample.RawValue==me)stats.host+=table["Working Set - Private"][key].Sample.RawValue;
                else stats.webCommit+=bytes;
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
        static async Task SampleUsage(string state,int me){
            
            await Task.Delay(1200);
            var a=await Task.Run(()=>Read(me));await Task.Delay(3000);
            var b=await Task.Run(()=>Read(me));
            double seconds=(b.wall-a.wall)/(double)Stopwatch.Frequency;
            double cpu=(b.cpu-a.cpu)/100000.0/seconds/Environment.ProcessorCount;
            var engines=a.gpu.Keys.Where(k=>b.gpu.ContainsKey(k)).GroupBy(k=>k.Substring(k.IndexOf("_luid",StringComparison.OrdinalIgnoreCase)));
            var usage=engines.Select(g=>g.Sum(k=>CounterSample.Calculate(a.gpu[k],b.gpu[k]))).DefaultIfEmpty(-1).Max();
            Log(string.Format("{0} privateMiB={1:F1} childPrivateMiB={2:F1} hostResidentMiB={3:F1} childResidentMiB={4:F1}",state,b.commit/1048576.0,b.webCommit/1048576.0,b.host/1048576.0,(b.ram-b.host)/1048576.0));
            Log(string.Format("{0} processes={1} ram={2:F1} cpu={3} gpu={4}",state,b.count,b.ram/1048576.0,
                cpu>=0 && a.count==b.count?cpu.ToString("F2"):"n/a",usage>=0?usage.ToString("F2"):"n/a"));
        }

    static string prefix,log;
    static T RetrySignal<T>(Func<T> io){
        for(int attempt=0;;attempt++){
            try{return io();}
            catch(IOException) when (attempt<80){System.Threading.Thread.Sleep(25);}
        }
    }
    static void Log(string line){
        RetrySignal(()=>{
            using(var stream=new FileStream(log,FileMode.Append,FileAccess.Write,FileShare.ReadWrite))
            using(var writer=new StreamWriter(stream))writer.WriteLine(prefix+line);
            return true;
        });
    }
    static int Main(string[] args) {
        System.Globalization.CultureInfo.DefaultThreadCurrentCulture=System.Globalization.CultureInfo.InvariantCulture;
        var listener=new TcpListener(IPAddress.Loopback,0); listener.Start();
        _=Task.Run(()=>Serve(listener));
        var signal=Path.GetFullPath(".build/trial-"+Guid.NewGuid().ToString("N")+".signal");
        log=Path.GetFullPath(args[0]);
        prefix=args[1]+" "+args[2]+" ";
        var config=new ProcessStartInfo(Path.GetFullPath(args[3])){UseShellExecute=false};
        config.EnvironmentVariables["VR_URL"]="http://127.0.0.1:"+((IPEndPoint)listener.LocalEndpoint).Port+"/p";
        config.EnvironmentVariables["VR_SIGNAL"]=signal;
        config.EnvironmentVariables["VR_LOG"]=log;
        config.EnvironmentVariables["VESPER_TRIAL"]=args[2];
        var stopwatch=Stopwatch.StartNew();
        config.EnvironmentVariables["VR_START"]=DateTimeOffset.UtcNow.ToUnixTimeMilliseconds().ToString();
        using(var p=Process.Start(config)){
            while(!p.WaitForExit(25)){
                if(File.Exists(signal)){
                    SampleUsage(RetrySignal(()=>File.ReadAllText(signal)),p.Id).GetAwaiter().GetResult();
                    RetrySignal(()=>{File.Delete(signal);return true;});
                }
                if(stopwatch.ElapsedMilliseconds>180000){Log("FAIL timeout");p.Kill();return 1;}
            }
            if(p.ExitCode!=0)Log("FAIL process exit "+p.ExitCode);
            return p.ExitCode;
        }
    }
}
