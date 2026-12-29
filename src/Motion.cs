using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Effects;
using System.Windows.Media.Imaging;
using System.Windows.Shapes;
using static System.Windows.Visibility;

namespace Vesper {
    partial class Browser {
        readonly Portrait portrait=new Portrait();
        // Keep the paths in scene coordinates and compensate the size of each dot.
        // Resizing does not restart animations or allocate new clocks.
        readonly Canvas particles=new Canvas();
        readonly ScaleTransform particleScale=new ScaleTransform();
        ScaleTransform dotScale;
        double particleWidth,particleHeight;
        int particleWall=-1;
        bool drawerOpen;
        bool Transitions => data.Motion && !data.NoTransitions && !closing && win.IsLoaded;
        int drawerVersion;
        static BlurEffect SoftFocus() => new BlurEffect { Radius=17, KernelType=KernelType.Gaussian, RenderingBias=RenderingBias.Quality };
        void InitMotion() {
            Get<Canvas>("Scene").Children.Add(portrait);
            particles.RenderTransform=particleScale;
            var stars=Get<Canvas>("Stars");
            stars.Children.Add(particles);
            stars.SizeChanged+=(s,e)=>ScaleParticles(e.NewSize);
            Get<Grid>("Veil").MouseLeftButtonDown+=(s,e)=>{Dismiss();e.Handled=true;};

            skyTimer.Interval=TimeSpan.FromMilliseconds(800);
        }
        void PositionPortrait(Image sky) {
            double sx=sky.Width/1672,sy=sky.Height/941;
            portrait.RenderTransform=new ScaleTransform(sx,sy);
            portrait.Mist=data.Wallpaper==0;
            portrait.InvalidateVisual();
            Canvas.SetLeft(portrait,Canvas.GetLeft(sky)+(portrait.Mist?0:Portrait.OriginX*sx));
            Canvas.SetTop(portrait,Canvas.GetTop(sky)+Portrait.OriginY*sy);
            portrait.Opacity=sky.Opacity;
        }
        void ScaleParticles(Size size) {
            if(particleWall<0 || size.Width<=0 || size.Height<=0)return;
            particleScale.ScaleX=size.Width/particleWidth;
            particleScale.ScaleY=size.Height/particleHeight;
            dotScale.ScaleX=1/particleScale.ScaleX;
            dotScale.ScaleY=1/particleScale.ScaleY;
        }
        void ClearParticles() {
            if(particleWall<0)return;
            skyTimer.Stop();
            foreach(UIElement dot in particles.Children) {
                if(dot.RenderTransform is TransformGroup group) {
                    var shift=(TranslateTransform)group.Children[1];
                    shift.BeginAnimation(TranslateTransform.XProperty,null);
                    shift.BeginAnimation(TranslateTransform.YProperty,null);
                } else dot.BeginAnimation(UIElement.OpacityProperty,null);
            }
            particles.Children.Clear();
            dotScale=null;
            var stars=Get<Canvas>("Stars");
            // Only the transient meteor trails are outside the particle layer.
            if(stars.Children.Count>1)stars.Children.RemoveRange(1,stars.Children.Count-1);
            particleWall=-1;
        }
        void StopScene() {
            portrait.Play(false);
            gif?.Play(false);
            ClearParticles();
        }
        void Animate() {
            bool on=data.Motion;
            string symbol=on?"\uE769":"\uE768";
            if((motion.Content as TextBlock)?.Text!=symbol) {
                motion.Content=Glyph(symbol,14);
                motion.ToolTip=on?"Pause animations":"Resume animations";
            }
            portrait.Visibility=on && !data.StillPortrait && data.Wallpaper!=2?Visible:Collapsed;
            if(!on || closing || current==null || current.Url!="" || drawerOpen || preferences || win.WindowState==WindowState.Minimized) {
                StopScene();return;
            }
            portrait.Play(!data.StillPortrait && data.Wallpaper!=2);
            gif?.Play(!data.StillPortrait);
            if(data.NoMeteors || data.Wallpaper==2) {ClearParticles();return;}
            if(particleWall==data.Wallpaper)return;
            ClearParticles();
            var stage=Get<Grid>("Stage");
            particles.Width=particleWidth=Math.Max(1,stage.ActualWidth);
            particles.Height=particleHeight=Math.Max(1,stage.ActualHeight);
            dotScale=new ScaleTransform();
            particleWall=data.Wallpaper;
            ScaleParticles(new Size(particleWidth,particleHeight));
            if(particleWall==0) Snow();
            else {Twinkle();skyTimer.Start();}
        }
        void Snow() {
            double w=particleWidth,h=particleHeight;
            for(int i=0;i<58;i++){
                double r=.9+random.NextDouble()*2.2;
                var flake=new Ellipse {Width=r,Height=r,Fill=Brushes.White,Opacity=.15+r*.11};
                var shift=new TranslateTransform();
                var transform=new TransformGroup();
                transform.Children.Add(dotScale);
                transform.Children.Add(shift);
                flake.RenderTransform=transform;
                Canvas.SetLeft(flake,w*random.NextDouble()+40);
                var dur=TimeSpan.FromSeconds(31/r);
                var fall=new DoubleAnimation(-5,h+4,dur){RepeatBehavior=RepeatBehavior.Forever,BeginTime=TimeSpan.FromSeconds(-dur.TotalSeconds*random.NextDouble())};
                var drift=new DoubleAnimation(0,-50-r*22,TimeSpan.FromSeconds(3+r)){AutoReverse=true,RepeatBehavior=RepeatBehavior.Forever};
                Timeline.SetDesiredFrameRate(fall,24);Timeline.SetDesiredFrameRate(drift,24);
                shift.BeginAnimation(TranslateTransform.YProperty,fall);
                shift.BeginAnimation(TranslateTransform.XProperty,drift);
                particles.Children.Add(flake);
            }
        }
        void Twinkle() {
            var star=Geometry.Parse("M0,5 Q4.7,4.7 5,0 Q5.3,4.7 10,5 Q5.3,5.3 5,10 Q4.7,5.3 0,5");
            star.Freeze();
            for(int i=0;i<21;i++) {
                double size=2+random.NextDouble()*5.5;
                var p=new Path {Data=star,Fill=i%3==0?Accent:Brushes.Lavender,Stretch=Stretch.Fill,Width=size,Height=size,Opacity=.08};
                double x=random.NextDouble()*.56,y=random.NextDouble()*.80;
                if(y>.25 && y<.68 && x<.52)y*=.32;
                Canvas.SetLeft(p,x*particleWidth);Canvas.SetTop(p,y*particleHeight);
                p.RenderTransform=dotScale;
                var twinkle=new DoubleAnimation(.09,.4+random.NextDouble()*.55,TimeSpan.FromSeconds(1+random.NextDouble()*2)) {
                    BeginTime=TimeSpan.FromSeconds(random.NextDouble()*1.9),AutoReverse=true,RepeatBehavior=RepeatBehavior.Forever
                };
                Timeline.SetDesiredFrameRate(twinkle,15);
                p.BeginAnimation(UIElement.OpacityProperty,twinkle);
                particles.Children.Add(p);
            }
        }
        void Meteor() {
            if(data.Wallpaper!=1)return;
            var sky=Get<Canvas>("Stars");
            var trail=new Canvas {Opacity=0,IsHitTestVisible=false};
            double n=.65+random.NextDouble()*.65;
            var glow=new Ellipse {Width=22,Height=22,Fill=new RadialGradientBrush(Color.FromArgb(170,255,136,132),Colors.Transparent)};
            Canvas.SetLeft(glow,-11);Canvas.SetTop(glow,-11);trail.Children.Add(glow);
            var tail=new Polygon { Points=new PointCollection{new Point(0,-1.2),new Point(141,0),new Point(0,1.2)},
                Fill=new LinearGradientBrush(Color.FromRgb(255,178,156),Color.FromArgb(0,246,103,156),0)};
            trail.Children.Add(tail);
            var head=new Ellipse{Width=3.2,Height=3.2,Fill=Brushes.FloralWhite};
            Canvas.SetLeft(head,-1.6);Canvas.SetTop(head,-1.6);trail.Children.Add(head);
            var shift=new TranslateTransform();
            var transforms=new TransformGroup();
            transforms.Children.Add(new ScaleTransform(n,n));transforms.Children.Add(new RotateTransform(-31));transforms.Children.Add(shift);
            trail.RenderTransform=transforms;
            Canvas.SetLeft(trail,sky.ActualWidth*(.19+.39*random.NextDouble()));
            Canvas.SetTop(trail,sky.ActualHeight*(random.Next(4)==0?.59:random.NextDouble()*.19));
            sky.Children.Add(trail);
            double length=(.23+random.NextDouble()*.12)*sky.ActualWidth;
            TimeSpan duration=TimeSpan.FromSeconds(1.55+random.NextDouble()*.9);
            shift.BeginAnimation(TranslateTransform.XProperty,new DoubleAnimation(0,-length,duration));
            shift.BeginAnimation(TranslateTransform.YProperty,new DoubleAnimation(0,length*.6,duration));
            var fade=new DoubleAnimation(0,.94,TimeSpan.FromTicks(duration.Ticks/2)){AutoReverse=true};
            fade.Completed+=(s,e)=>sky.Children.Remove(trail);
            trail.BeginAnimation(UIElement.OpacityProperty,fade);
        }

        static DoubleAnimation Ease(double from,double to,int ms) =>
            new DoubleAnimation(from,to,TimeSpan.FromMilliseconds(ms)) {
                EasingFunction=new CubicEase {EasingMode=EasingMode.EaseOut},FillBehavior=FillBehavior.Stop
            };
        void Reveal(FrameworkElement item,double x,double y,int ms) {
            if(!Transitions)return;
            var shift=new TranslateTransform();
            item.RenderTransform=shift;
            if(x!=0)shift.BeginAnimation(TranslateTransform.XProperty,Ease(x,0,ms));
            if(y!=0)shift.BeginAnimation(TranslateTransform.YProperty,Ease(y,0,ms));
            item.BeginAnimation(UIElement.OpacityProperty,Ease(0,1,ms));
        }
        void Lift(Button b,FrameworkElement tile) {
            var shift=new TranslateTransform();
            tile.RenderTransform=shift;
            void Move(double y) {
                var start=shift.Y;
                shift.Y=y;
                shift.BeginAnimation(TranslateTransform.YProperty,Transitions?Ease(start,y,190):null);
            }
            b.MouseEnter+=(s,e)=>{if(Transitions)Move(-5);};
            b.MouseLeave+=(s,e)=>Move(0);
        }
        void TabColor(Tab t) {
            t.Header.BorderBrush=t==current?iconInk:Brushes.Transparent;
            Color goal=t==current ? ((SolidColorBrush)Tile).Color :
                t.Header.IsMouseOver ? tint.Color : Color.FromArgb(0,28,30,47);
            var b=t.Header.Background as SolidColorBrush;
            if(b==null || b.IsFrozen) {t.Header.Background=new SolidColorBrush(goal);return;}
            if((Color)b.GetAnimationBaseValue(SolidColorBrush.ColorProperty)==goal)return;
            var start=b.Color;
            b.Color=goal;
            b.BeginAnimation(SolidColorBrush.ColorProperty,Transitions?
                new ColorAnimation(start,goal,TimeSpan.FromMilliseconds(155)){FillBehavior=FillBehavior.Stop}:null);
        }
        void RemoveHeader(Border header) {
            var strip=Row("Strip");
            if(!Transitions || !header.IsVisible || header.ActualWidth<3) {strip.Children.Remove(header);return;}
            header.IsHitTestVisible=false;
            header.ClipToBounds=true;
            double start=header.ActualWidth;
            header.Width=0;
            var shrink=Ease(start,0,175);
            shrink.Completed+=(s,e)=>strip.Children.Remove(header);
            header.BeginAnimation(FrameworkElement.WidthProperty,shrink);
            header.BeginAnimation(UIElement.OpacityProperty,Ease(header.Opacity,0,145));
        }
        void ShowDrawer() {
            var box=Get<Border>("Drawer");
            var veil=Get<Grid>("Veil");
            bool overlay=current?.Url=="";
            bool fresh=!drawerOpen;
            drawerOpen=true;drawerVersion++;
            Grid.SetColumn(box,overlay?0:1);
            box.CornerRadius=new CornerRadius(overlay?16:0);
            box.Margin=new Thickness(overlay?12:0);
            box.Visibility=Visible;
            box.IsHitTestVisible=true;
            veil.Visibility=overlay?Visible:Collapsed;
            if(fresh) {
                StopScene();
                box.BeginAnimation(UIElement.OpacityProperty,null);
                veil.BeginAnimation(UIElement.OpacityProperty,null);
                box.RenderTransform=Transform.Identity;
                if(overlay) {
                    Get<Grid>("Home").Effect=SoftFocus();
                    if(Transitions)veil.BeginAnimation(UIElement.OpacityProperty,Ease(0,1,190));
                }
                Reveal(box,32,0,225);
            } else Reveal(Row("Body"),0,6,150);
        }
        void HideDrawer(bool immediate=false) {
            var box=Get<Border>("Drawer");
            if(!drawerOpen && (!immediate || box.Visibility==Collapsed))return;
            drawerOpen=false;
            int version=++drawerVersion;
            var veil=Get<Grid>("Veil");
            box.IsHitTestVisible=false;
            void Finish() {
                if(version!=drawerVersion)return;
                Get<Grid>("Home").Effect=null;
                veil.Visibility=box.Visibility=Collapsed;
                Row("Body").Children.Clear();
                ClearLibrary();
                Animate();
            }
            if(immediate || !Transitions || veil.Visibility!=Visible) {Finish();return;}
            var fade=Ease(box.Opacity,0,155);
            fade.Completed+=(s,e)=>Finish();
            box.BeginAnimation(UIElement.OpacityProperty,fade);
            veil.BeginAnimation(UIElement.OpacityProperty,Ease(veil.Opacity,0,155));
            var shift=new TranslateTransform();
            box.RenderTransform=shift;
            shift.BeginAnimation(TranslateTransform.XProperty,Ease(0,26,155));
        }
    }
}

