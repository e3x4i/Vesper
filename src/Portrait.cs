using System;
using System.Diagnostics;
using System.Windows;
using System.Windows.Media;
using System.Windows.Threading;

namespace Vesper {
    // A small transparent drawing layer, in the original illustration's coordinates.
    // The base image never changes. Only strands, the visible eyelid and lashes move.
    sealed partial class Portrait : FrameworkElement {
        internal const double OriginX=1020, OriginY=0;
        readonly DispatcherTimer tick = new DispatcherTimer(DispatcherPriority.Background);
        readonly Stopwatch elapsed = new Stopwatch();
        readonly Random rng = new Random();
        double blinkAt=2.25, time, lid;
        bool secondBlink;
        public bool Running => tick.IsEnabled;
        public Portrait() {
            Width=652; Height=815; IsHitTestVisible=false;
            tick.Interval=TimeSpan.FromMilliseconds(32);
            tick.Tick+=(s,e)=>{
                double now=elapsed.Elapsed.TotalSeconds;
                double dt=now-blinkAt;
                if(dt>.24) {
                    bool pair=!secondBlink && rng.Next(6)==0;
                    blinkAt=now+(pair?.12:2.7+rng.NextDouble()*3.8);
                    secondBlink=pair;
                }
                Pose(now,Blink(dt));
            };
        }
        public void Play(bool play) {
            if(play==Running)return;
            if(play) {elapsed.Start();tick.Start();}
            else {tick.Stop();elapsed.Stop();Pose(time,0);}
        }
        internal static double Blink(double dt) {
            if(dt<=0 || dt>=.24)return 0;
            double x=dt<.085 ? dt/.085 : dt<.12 ? 1 : (.24-dt)/.12;
            return x*x*(3-2*x);
        }
        internal void Pose(double seconds,double closure) {
            time=seconds;lid=closure;InvalidateVisual();
        }
        static Color C(string hex)=>(Color)ColorConverter.ConvertFromString("#"+hex);
        static Brush Solid(string hex) {
            var b=new SolidColorBrush(C(hex));b.Freeze();return b;
        }
        static Brush Gradient(string a,string b,string c,double middle=.55) {
            var g=new LinearGradientBrush(C(a),C(c),0);
            g.GradientStops.Add(new GradientStop(C(b),middle));
            g.Freeze();return g;
        }
        static readonly Brush lidSkin=Gradient("B57483","AC6572","925470",.39),
            inner=Gradient("00FCA288","E6E3958E","00945672"),
            ink=Gradient("65271428","27101D","501D30"),
            crease=Solid("91753246"),
            glow=Gradient("10FFDADB","F5FFD2B2","FFF1CC"),
            lilac=Gradient("108168A6","DAB29ADE","F1FFBDA4",.68),
            violet=Gradient("007D669A","F5785D99","B8B09DE2"),
            copper=Gradient("00FA6C6B","E5E55C69","FC9B80"),
            pearl=Gradient("00BE91B2","F4FFB7AC","EEFFE9D3");
        static readonly Pen edge=new Pen(Solid("8B492445"),.72);
        static readonly Pen shine=new Pen(Solid("BCFFD6BE"),.83);
        static readonly Pen fine=new Pen(Solid("B6C8ABEB"),.67);
        static readonly Pen fold=new Pen(crease,.82);
        static readonly TranslateTransform origin=new TranslateTransform(-OriginX,-OriginY);
        static Point P(double x,double y)=>new Point(x,y);

        // Two cubic edges define a tapered ribbon. The root is fixed. A gust travels
        // along the strand, with longer delay and more deflection toward the free tip.
        void Strand(DrawingContext dc,Brush color,Point a,Point b,Point c,Point d,
                    double width,double wave,double phase,Pen glint=null) {
            double t=time*1.64+phase;
            double Wind(double lag)=>Math.Sin(t-lag)*.70+Math.Sin(2.06*t-1.41*lag)*.19+Math.Sin(.52*t-lag)*.33;
            double k=wave*Wind(1.68);
            b.Y+=wave*.27*Wind(.35);
            c.Y+=wave*.84*Wind(.97);
            d.Y+=k;
            d.X+=k*.15;
            c.X-=wave*.18*Wind(.45);
            var path=new StreamGeometry();
            using(var g=path.Open()) {
                g.BeginFigure(a,true,false);
                g.BezierTo(b,c,d,true,false);
                g.BezierTo(P(c.X,c.Y+width*.5),P(b.X,b.Y+width*1.36),a,false,false);
            }
            path.Freeze();
            dc.DrawGeometry(color,glint,path);
        }
        static StreamGeometry Arc(Point a,Point b,Point c,Point d) {
            var path=new StreamGeometry();
            using(var g=path.Open()) {
                g.BeginFigure(a,false,false);
                g.BezierTo(b,c,d,true,false);
            }
            path.Freeze();return path;
        }
        static void Lash(DrawingContext dc,Point root,Point bend,Point tip,double thickness) {
            var path=new StreamGeometry();
            using(var g=path.Open()){
                g.BeginFigure(root,true,true);
                g.QuadraticBezierTo(bend,tip,false,false);
                g.QuadraticBezierTo(P(bend.X,bend.Y+thickness*.65),P(root.X,root.Y+thickness),false,false);
            }
            dc.DrawGeometry(ink,null,path);
        }
        void Eyelid(DrawingContext dc) {
            double u=lid;
            if(u<.012)return;
            // The inner and outer canthi stay in place. The outer rim sweeps down
            // over the iris, meeting the lower waterline with a slight upward tilt.
            Point a=P(1194,353),b=P(1200+3*u,310+44*u),
                c=P(1218+7*u,324+29*u),d=P(1243,341);
            var fill=new StreamGeometry();
            using(var g=fill.Open()){
                g.BeginFigure(a,true,true);
                g.BezierTo(P(1189,337),P(1180,328),P(1199,318),false,false);
                g.BezierTo(P(1217,313),P(1244,323),P(1255,343),false,false);
                g.QuadraticBezierTo(P(1249,346),d,false,false);
                g.BezierTo(c,b,a,false,false);
            }
            dc.PushOpacity(Math.Min(1,u*5.5));
            dc.DrawGeometry(lidSkin,null,fill);
            dc.DrawGeometry(null,fold,Arc(P(1199,325+7*u),P(1207,313+10*u),P(1222,319+5*u),P(1237,331+3*u)));
            var lash=new StreamGeometry();
            using(var g=lash.Open()){
                g.BeginFigure(a,true,true);
                g.BezierTo(b,c,d,false,false);
                g.QuadraticBezierTo(P(1249,343),P(1255,341+4*u),false,false);
                g.QuadraticBezierTo(P(1249,344+4*u),P(1242,344),false,false);
                g.BezierTo(P(c.X,c.Y+5-1.6*u),P(b.X,b.Y+7-4*u),a,false,false);
            }
            dc.DrawGeometry(ink,null,lash);
            for(int j=0;j<9;j++) {
                double f=.25+j*.084,v=1-f;
                double x=v*v*v*a.X+3*v*v*f*b.X+3*v*f*f*c.X+f*f*f*d.X;
                double y=v*v*v*a.Y+3*v*v*f*b.Y+3*v*f*f*c.Y+f*f*f*d.Y;
                double dx=15*(f-.52)+3,dy=(j%2==0?7:4.8)*(2.15*u-1);
                Lash(dc,P(x,y+1.5),P(x+dx*.65,y+dy*.32+1),P(x+dx,y+dy),2.3);
            }
            dc.DrawEllipse(inner,null,P(1211,321+14*u),10,1.1);
            dc.Pop();
        }
        protected override void OnRender(DrawingContext dc) {
            if(Mist){DrawAngel(dc);return;}
            dc.PushTransform(origin);
            // Stray hairs above the crown and across the moon.
            Strand(dc,pearl,P(1370,186),P(1516,227),P(1453,13),P(1612,-12),3,18,.1,shine);
            Strand(dc,glow,P(1426,209),P(1511,185),P(1550,28),P(1704,64),5,31,.3,shine);
            Strand(dc,lilac,P(1445,212),P(1548,191),P(1553,58),P(1708,48),10,38,.5,fine);
            Strand(dc,pearl,P(1440,209),P(1555,140),P(1614,212),P(1701,103),4,27,.95,shine);
            Strand(dc,glow,P(1217,215),P(1152,229),P(1116,312),P(1083,280),2,12,1.2);
            Strand(dc,pearl,P(1180,273),P(1119,350),P(1094,420),P(1039,392),3,16,1.4,shine);
            // Separate layers at the temple and beside the flower.
            Strand(dc,lilac,P(1512,334),P(1589,420),P(1692,279),P(1700,237),14,33,.3,fine);
            Strand(dc,pearl,P(1493,342),P(1551,436),P(1675,307),P(1698,303),4,26,.61,shine);
            Strand(dc,copper,P(1477,342),P(1511,435),P(1619,441),P(1710,394),4,32,.82);
            Strand(dc,violet,P(1287,333),P(1370,469),P(1512,549),P(1719,430),15,45,1.03,edge);
            Strand(dc,lilac,P(1305,366),P(1431,512),P(1539,530),P(1706,441),8,42,1.18,fine);
            Strand(dc,pearl,P(1375,403),P(1484,488),P(1629,555),P(1705,442),3,36,1.58);
            Strand(dc,copper,P(1455,346),P(1502,506),P(1597,540),P(1711,521),3.6,38,1.42);
            // Longer locks across the shoulder, with a softer delayed wave.
            Strand(dc,violet,P(1330,429),P(1423,652),P(1613,524),P(1703,581),12,28,.45,edge);
            Strand(dc,lilac,P(1297,637),P(1376,540),P(1488,683),P(1654,500),9,32,1.66,fine);
            Strand(dc,pearl,P(1332,614),P(1446,563),P(1528,694),P(1669,491),3,37,1.91,shine);
            Strand(dc,violet,P(1276,634),P(1422,574),P(1490,848),P(1703,702),14,35,2.05,edge);
            Strand(dc,lilac,P(1270,634),P(1451,583),P(1483,871),P(1707,683),3,32,2.2,fine);
            Eyelid(dc);
            dc.Pop();
        }
    }
}
