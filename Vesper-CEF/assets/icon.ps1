# Recreate the application icon from its vector geometry using Windows PowerShell.
Add-Type -AssemblyName PresentationCore,WindowsBase,PresentationFramework
$visual=New-Object Windows.Media.DrawingVisual
$ctx=$visual.RenderOpen()
$bg=[Windows.Media.BrushConverter]::new().ConvertFromString('#16181E')
$glow=[Windows.Media.LinearGradientBrush]::new([Windows.Media.Colors]::White,[Windows.Media.Colors]::LightSteelBlue,70)
$ctx.DrawRoundedRectangle($bg,$null,[Windows.Rect]::new(0,0,256,256),62,62)
$ctx.DrawGeometry($glow,$null,[Windows.Media.Geometry]::Parse('M12,43 L66,43 L132,169 L106,218 Z M116,218 L202,43 L246,43 L157,218 Z M90,43 L165,43 L131,109 Z'))
$ctx.Close()
$b=[Windows.Media.Imaging.RenderTargetBitmap]::new(256,256,96,96,[Windows.Media.PixelFormats]::Pbgra32)
$b.Render($visual)
$enc=[Windows.Media.Imaging.PngBitmapEncoder]::new()
$enc.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($b))
$ms=New-Object IO.MemoryStream
$enc.Save($ms)
$wr=[IO.BinaryWriter]::new([IO.File]::Create("$PSScriptRoot\Vesper.ico"))
$wr.Write([byte[]](0,0,1,0,1,0,0,0,0,0,1,0,32,0))
$wr.Write([int]$ms.Length)
$wr.Write([int]22)
$wr.Write($ms.ToArray())
$wr.Close()

