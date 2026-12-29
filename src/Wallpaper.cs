using System;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using D=System.Drawing;
using DI=System.Drawing.Imaging;
using Microsoft.Win32;

namespace Vesper {
    sealed class AnimatedWall:IDisposable {
        readonly MemoryStream stream;
        readonly D.Image image;
        readonly D.Bitmap buffer;
        readonly D.Graphics painter;
        readonly DispatcherTimer timer=new DispatcherTimer(DispatcherPriority.Background);
        readonly int[] delay;
        public readonly WriteableBitmap Frame;
        int index;
        public bool Playing=>timer.IsEnabled;
        public AnimatedWall(byte[] bytes) {
            stream=new MemoryStream(bytes);
            try {
                image=D.Image.FromStream(stream);
                if(image.RawFormat.Guid!=DI.ImageFormat.Gif.Guid || (long)image.Width*image.Height>24000000)throw new InvalidDataException();
                int count=image.GetFrameCount(DI.FrameDimension.Time);
                byte[] durations=image.PropertyIdList.Contains(0x5100)?image.GetPropertyItem(0x5100).Value:new byte[0];
                delay=new int[count];
                for(int i=0;i<count;i++){
                    int ticks=durations.Length>=(i+1)*4?BitConverter.ToInt32(durations,i*4):10;
                    delay[i]=ticks<=1?100:Math.Max(30,Math.Min(ticks,6000)*10);
                }
                double scale=Math.Min(1,1920.0/Math.Max(image.Width,image.Height));
                int w=Math.Max(1,(int)(image.Width*scale)),h=Math.Max(1,(int)(image.Height*scale));
                Frame=new WriteableBitmap(w,h,96,96,PixelFormats.Pbgra32,null);
                // Wrap WPF's stable back buffer rather than keeping a second copy of every frame.
                Frame.Lock();
                try {
                    buffer=new D.Bitmap(w,h,Frame.BackBufferStride,DI.PixelFormat.Format32bppPArgb,Frame.BackBuffer);
                    painter=D.Graphics.FromImage(buffer);
                    painter.CompositingMode=D.Drawing2D.CompositingMode.SourceCopy;
                } finally {Frame.Unlock();}
                Draw();
                timer.Tick+=(s,e)=>{try{index=(index+1)%count;Draw();}catch{timer.Stop();}};
            } catch {Dispose();throw;}
        }
        void Draw(){
            int w=buffer.Width,h=buffer.Height;
            image.SelectActiveFrame(DI.FrameDimension.Time,index);
            Frame.Lock();
            try {
                painter.DrawImage(image,0,0,w,h);
                painter.Flush(D.Drawing2D.FlushIntention.Sync);
                Frame.AddDirtyRect(new Int32Rect(0,0,w,h));
            } finally {Frame.Unlock();}
            timer.Interval=TimeSpan.FromMilliseconds(delay[index]);
        }
        public void Play(bool active) {if(active && delay.Length>1)timer.Start();else timer.Stop();}
        public void Dispose(){timer.Stop();painter?.Dispose();buffer?.Dispose();image?.Dispose();stream.Dispose();}
    }
    partial class Browser {
        AnimatedWall gif;
        readonly BitmapSource[] thumbs=new BitmapSource[3];
        static readonly string[] formats={".jpg",".jpeg",".png",".gif"};
        string CustomPath=>Path.Combine(directory,"background"+data.CustomExtension);
        bool HasCustom=>formats.Contains(data.CustomExtension) && File.Exists(CustomPath);
        static BitmapSource Decode(Stream input,int width,int height=0) {
            using(input) {
                var bitmap=new BitmapImage();
                bitmap.BeginInit();bitmap.StreamSource=input;bitmap.CacheOption=BitmapCacheOption.OnLoad;
                if(width>0)bitmap.DecodePixelWidth=width;
                else if(height>0)bitmap.DecodePixelHeight=height;
                bitmap.EndInit();bitmap.Freeze();return bitmap;
            }
        }
        BitmapSource BuiltIn(int n,int width=0)=>Decode(Asset(n==0?"mist.png":"night.png"),width);
        BitmapSource Thumbnail(int n){
            if(thumbs[n]!=null)return thumbs[n];
            try{
                if(n<2)return thumbs[n]=BuiltIn(n,280);
                using(var input=File.OpenRead(CustomPath)) {
                    var frame=BitmapDecoder.Create(input,BitmapCreateOptions.DelayCreation,BitmapCacheOption.None).Frames[0];
                    int w=frame.PixelWidth,h=frame.PixelHeight;
                    return thumbs[n]=w>=h?Decode(File.OpenRead(CustomPath),Math.Min(w,240)):
                        Decode(File.OpenRead(CustomPath),0,Math.Min(h,240));
                }
            }
            catch{return null;}
        }
        void SetWall(int n,BitmapSource source,AnimatedWall animation) {
            gif?.Dispose();gif=animation;data.Wallpaper=n;
            Get<Image>("Sky").Source=source;
            ApplyShade();
        }
        void ApplyShade() {
            // Leave the focal side of each wallpaper visible. Put the strongest
            // contrast behind the wordmark, clock and shortcut labels.
            bool light=data.Theme==2, black=data.Theme==1;
            Color near=ColorOf(light?"#D5F4F6FA":black?"#CC000000":"#960E1016");
            Color far=ColorOf(light?"#27F4F6FA":black?"#44000000":"#0B101217");
            var shade=Get<System.Windows.Shapes.Rectangle>("Shade");
            shade.Fill=data.Wallpaper==2?Ink(light?"#AAF5F7FC":black?"#A0000000":"#85070913"):
                new LinearGradientBrush(near,far,new Point(data.Wallpaper==0?.72:.28,.5),
                    new Point(data.Wallpaper==0?0:1,.5));
        }
        void LoadWall() {
            if(data.Wallpaper==2 && HasCustom){
                try{ReadCustom(File.ReadAllBytes(CustomPath),data.CustomExtension,false);return;}catch{}
            }
            int n=data.Wallpaper==1?1:0;
            SetWall(n,BuiltIn(n),null);
        }
        void ReadCustom(byte[] bytes,string extension,bool save) {
            if(!formats.Contains(extension))throw new InvalidDataException();
            AnimatedWall movie=null;
            try{
                if(extension==".gif")movie=new AnimatedWall(bytes);
                BitmapSource source=movie?.Frame;
                if(source==null){
                    using(var stream=new MemoryStream(bytes)){
                        var decoder=BitmapDecoder.Create(stream,BitmapCreateOptions.DelayCreation,BitmapCacheOption.None);
                        var f=decoder.Frames[0];
                        if(!(decoder is PngBitmapDecoder || decoder is JpegBitmapDecoder) || (long)f.PixelWidth*f.PixelHeight>120000000)throw new InvalidDataException();
                        source=f.PixelWidth>=f.PixelHeight?
                            Decode(new MemoryStream(bytes),Math.Min(f.PixelWidth,3840)):
                            Decode(new MemoryStream(bytes),0,Math.Min(f.PixelHeight,3840));
                    }
                }
                if(save){
                    string path=Path.Combine(directory,"background"+extension);
                    File.WriteAllBytes(path+".tmp",bytes);
                    if(File.Exists(path))File.Replace(path+".tmp",path,null);else File.Move(path+".tmp",path);
                    data.CustomExtension=extension;thumbs[2]=null;
                }
                SetWall(2,source,movie);
            } catch {movie?.Dispose();throw;}
        }
        void WallChanged() {
            Changed();Layout();Animate();

            RenderPreferences();
        }
        void SwitchWall(int n) {
            if(data.Wallpaper==n)return;
            data.Wallpaper=n;LoadWall();WallChanged();
        }
        void Import() {
            var picker=new OpenFileDialog {Title="Choose a wallpaper",Filter="Images|*.png;*.jpg;*.jpeg;*.gif",CheckFileExists=true};
            if(picker.ShowDialog(win)!=true)return;
            try{
                ReadCustom(File.ReadAllBytes(picker.FileName),Path.GetExtension(picker.FileName).ToLowerInvariant(),true);
                WallChanged();
            } catch(Exception ex){MessageBox.Show(win,"Couldn’t load the image. Choose a valid PNG, JPEG or GIF file. "+ErrorCode(ex),"Vesper");}
        }
    }
}

