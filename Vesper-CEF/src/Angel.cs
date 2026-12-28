using System;
using System.Windows;
using System.Windows.Media;

namespace Vesper {
    sealed partial class Portrait {
        internal bool Mist;
        static readonly Brush pencil=Solid("C5101014"),hairShade=Gradient("00666970","BD73767A","0045494C");
        static readonly Pen graphite=new Pen(pencil,1.35),thin=new Pen(Solid("A1111115"),.85);
        static readonly Brush haloGlow=new RadialGradientBrush(Color.FromArgb(125,243,248,255),Colors.Transparent);
        static readonly Brush lidGray=Gradient("74767B","717479","6E7075");
        void DrawAngel(DrawingContext dc) {
            double breeze=Math.Sin(time*1.4)+.24*Math.Sin(time*3.1);
            dc.PushTransform(new RotateTransform(-28,293,170));
            dc.PushOpacity(.38+.18*Math.Sin(time*1.3));
            dc.DrawEllipse(haloGlow,null,P(293,170),98,53);
            dc.Pop();dc.Pop();
            Strand(dc,pencil,P(295,218),P(230,249),P(247,338),P(219,398),1,9,1,thin);
            Strand(dc,pencil,P(305,217),P(235,278),P(267,370),P(222,438),1,12,1.4,thin);
            Strand(dc,hairShade,P(281,265),P(244,329),P(291,406),P(246,495),9,16,1.26,thin);
            Strand(dc,pencil,P(281,335),P(267,394),P(281,461),P(237,503),1,12,1.4,thin);
            Strand(dc,pencil,P(384,198),P(441,235),P(424,277),P(465,251),1,9,.2,thin);
            Strand(dc,pencil,P(413,271),P(441,300),P(424,368),P(461,399),1,11,.7,thin);
            for(int i=0;i<5;i++){
                double x=55+i*34,y=719+Math.Sin(i*.68)*50;
                double wind=9*breeze+i*Math.Sin(time*1.7-i*.45);
                dc.DrawGeometry(null,thin,Arc(P(x+96,622+i*9),P(x+55,669+i*6),P(x+46,y+wind-10),P(x-8,y+wind)));
                dc.DrawGeometry(null,graphite,Arc(P(x-8,y+wind),P(x+3,y+wind+2),P(x+44,y-6),P(x+69,y-38)));
            }
            if(lid<.03)return;
            dc.PushOpacity(Math.Min(1,lid*4));
            var cover=new StreamGeometry();
            using(var g=cover.Open()){
                g.BeginFigure(P(329,330),true,true);
                g.BezierTo(P(337,319),P(351,320),P(363,325),false,false);
                g.LineTo(P(355,328+27*lid),false,false);
                g.QuadraticBezierTo(P(346,321+41*lid),P(331,335+20*lid),false,false);
            }
            dc.DrawGeometry(lidGray,null,cover);
            dc.DrawGeometry(null,new Pen(Brushes.Black,2.75),Arc(P(329,335+15*lid),P(341,323+35*lid),P(352,323+31*lid),P(361,329+17*lid)));
            dc.DrawGeometry(null,thin,Arc(P(345,314),P(339,323),P(344,330),P(340,349)));
            dc.Pop();
        }
    }
}
