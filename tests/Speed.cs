using System;
using System.IO;
using System.Diagnostics;
using System.Threading.Tasks;
using System.Net;
using System.Net.Sockets;
using System.Windows;
namespace Vesper {
    partial class Browser {
        static int Verify() {
            var app=new Application();
            var path=Path.GetFullPath(".build/perf-"+Guid.NewGuid().ToString("N"));
            var b=new Browser(path);
            var server=new TcpListener(IPAddress.Loopback,0);server.Start();
            Task.Run(async ()=>{
                while(true) {
                    var c=await server.AcceptTcpClientAsync();
                    _=Task.Run(async ()=>{try{using(c) {
                        using(var stream=c.GetStream()) {
                            var reader=new StreamReader(stream);
                            while(!string.IsNullOrEmpty(await reader.ReadLineAsync())){}
                            var bytes=System.Text.Encoding.ASCII.GetBytes("HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: text/html\r\nContent-Length: 19\r\n\r\n<title>Test</title>");
                            await stream.WriteAsync(bytes,0,bytes.Length);
                        }
                    }}catch(IOException){}});
                }
            });
            b.win.ShowActivated=false;
            b.win.ContentRendered+=async(s,e)=>{
                if(b.win.Tag!=null)return;
                b.win.Tag=true;
                var version=typeof(Browser).Assembly.GetName().Version;
                var sw=new Stopwatch();
                int i=0;
                try {
                    string results="";
                    for(;i<4;i++){
                        if(i!=0)b.Add();
                        b.query.Text="http://127.0.0.1:"+((IPEndPoint)server.LocalEndpoint).Port+"/"+i;
                        await Task.Delay(1650);
                        sw.Restart();
                        b.Submit(b.query);
                        while(b.current.Loading && sw.ElapsedMilliseconds<25000)await Task.Delay(5);
                        sw.Stop();
                        if(b.current.Loading||b.current.FailedNavigation||b.current.Core==null)
                            throw new InvalidOperationException();
                        results+=" "+sw.ElapsedMilliseconds;
                    }
                    File.AppendAllText(".build/speed.txt",typeof(Browser).Assembly.GetName().Version+results+Environment.NewLine);
                    app.Shutdown(0);
                }catch(Exception ex){
                    File.AppendAllText(".build/speed.txt",version+" FAIL tab="+(i+1)+" ms="+sw.ElapsedMilliseconds+
                        " loading="+b.current.Loading+" failed="+b.current.FailedNavigation+
                        " hasCore="+(b.current.Core!=null)+" error="+ex.GetType().Name+Environment.NewLine);
                    app.Shutdown(1);
                }
            };
            return app.Run(b.win);
        }
    }
}
