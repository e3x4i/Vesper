param([switch]$Stage,[switch]$Check,[switch]$Bench)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$outDir=if($Stage -or $Check -or $Bench){'.stage'}else{'dist'}
New-Item -ItemType Directory -Force -Path .build,"$outDir\locales" | Out-Null
foreach($pair in @(
 'cefsharp.wpf 158.0.70 03A2AA338A4AAA929EAEEC85926BA5796978051F3C4F2DB48DD3958A186BF545',
 'cefsharp.common 158.0.70 8234F6C4DB7AA7F2195AFBC5F889D43AB19E227276380B33C66F238D7ADF88B3',
 'chromiumembeddedframework.runtime.win-x64 158.0.7 49FA6A4AAB2520876C5C6DE5B87B5AF7F5E1EB0CC43B3CF75210A5491488E212')){
 $id,$v,$hash=$pair.Split(' ')
 $zip=".build/$id.zip"
 if(!(Test-Path $zip)){Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/$id/$v/$id.$v.nupkg" -OutFile $zip -UseBasicParsing}
 if((Get-FileHash $zip).Hash -ne $hash){throw "Package mismatch $id"}
 if(!(Test-Path ".build/$id.$v.ready")){
    Expand-Archive $zip ".build/$id" -Force
    Set-Content ".build/$id.$v.ready" $hash
 }
}
$cef='.build\chromiumembeddedframework.runtime.win-x64'
$common='.build\cefsharp.common'
function Copy-VesperDependency($path,$dir){
 foreach($f in Get-ChildItem -File -Path $path){
    $target=Join-Path $dir $f.Name
    if(!(Test-Path $target) -or (Get-Item $target).LastWriteTimeUtc -ne $f.LastWriteTimeUtc -or (Get-Item $target).Length -ne $f.Length){Copy-Item -LiteralPath $f.FullName -Destination $target -Force}
 }
}
Copy-VesperDependency "$cef\runtimes\win-x64\native\*" $outDir
Copy-VesperDependency "$cef\CEF\win-x64\locales\en-US.pak" "$outDir\locales"
Copy-VesperDependency "$common\CefSharp\x64\*.dll" $outDir
Copy-VesperDependency "$common\CefSharp\x64\*.exe" $outDir
Copy-VesperDependency "$common\lib\net462\*.dll" $outDir
Copy-VesperDependency ".build\cefsharp.wpf\lib\net462\*.dll" $outDir
Copy-Item "$cef\LICENSE.txt" "$outDir\CEF-LICENSE.txt" -Force
Copy-Item "$common\LICENSE" "$outDir\CefSharp-LICENSE.txt" -Force
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$csc = & $vswhere -latest -products '*' -find 'MSBuild\**\Bin\Roslyn\csc.exe' | Select-Object -First 1
if (!$csc) { throw 'Install Visual Studio Build Tools with Roslyn C# compiler' }
$fx = "$env:windir\Microsoft.NET\Framework64\v4.0.30319"
$refs = @('mscorlib','System','System.Core','System.Xml','System.Runtime.Serialization','System.Drawing','System.Xaml','WPF\WindowsBase','WPF\PresentationCore','WPF\PresentationFramework') | ForEach-Object { "/r:$fx\$_.dll" }
foreach($name in 'CefSharp','CefSharp.Core','CefSharp.Core.Runtime','CefSharp.Wpf'){$refs+="/r:$outDir\$name.dll"}
$refs+="/r:$fx\System.Management.dll"
$flags=@('/nologo','/noconfig','/nostdlib','/langversion:latest','/platform:x64','/target:winexe','/optimize+','/codepage:65001','/win32icon:assets\Vesper.ico','/resource:assets\night.png,night.png','/resource:assets\mist.png,mist.png','/resource:src\Shell.xaml,Shell.xaml','/resource:assets\Vesper.ico,Vesper.ico')
& $csc @flags @refs "/out:$outDir\VesperCEF.exe" src\*.cs
if($LASTEXITCODE){throw 'Build failed'}
if($Check -or $Bench){
 & $csc @flags @refs /define:CHECK "/out:$outDir\MeasureCEF.exe" src\*.cs tests\Measure.cs
 if($LASTEXITCODE){throw 'Benchmark build failed'}
}
if($Check){
 $env:VESPER_TRIAL='smoke'
 $p=Start-Process "$PWD\$outDir\MeasureCEF.exe" -WindowStyle Hidden -WorkingDirectory "$PWD" -PassThru
 if(!$p.WaitForExit(60000) -or $p.ExitCode){throw 'Check failed'}
 Get-Content .build\checks.txt
}
