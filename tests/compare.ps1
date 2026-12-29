param([string[]]$Runs=@('cold1','cold2','cold3','warm1','warm2','warm3','load'),[switch]$RustOnly)
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$vswhere = "$([Environment]::GetFolderPath('ProgramFilesX86'))\Microsoft Visual Studio\Installer\vswhere.exe"
$csc = & $vswhere -latest -products '*' -find 'MSBuild\**\Bin\Roslyn\csc.exe' | Select-Object -First 1
if (!$csc) {throw 'Install Visual Studio Build Tools with Roslyn'}
& $csc /nologo /optimize+ /out:.build\Observer.exe tests\Observer.cs
if($LASTEXITCODE){throw 'Observer build failed'}
$bins=@{Rust='.stage\MeasureRust.exe'}
if(!$RustOnly){
    $fx="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
    $refs=@('mscorlib','System','System.Core','System.Xml','System.Runtime.Serialization','System.Drawing','System.Management','System.Xaml','WPF\WindowsBase','WPF\PresentationCore','WPF\PresentationFramework') | ForEach-Object { "/r:$fx\$_.dll" }
    foreach($engine in 'WebView2','CEF'){
        $parent=if($engine -eq 'WebView2'){'..'}else{'..\Vesper-CEF'}
        $dir=".build\$engine"
        New-Item -ItemType Directory -Path "$dir\src" -Force | Out-Null
        Copy-Item "$parent\src\*.cs","$parent\src\Shell.xaml" -Destination "$dir\src" -Force
        $deps=@()
        if($engine -eq 'WebView2'){
            if([Reflection.AssemblyName]::GetAssemblyName((Resolve-Path '..\dist\Vesper.exe')).Version.ToString() -ne '0.4.1.0'){throw 'Expected adjacent Vesper 0.4.1'}
            Copy-Item ..\dist\*.dll -Destination $dir -Force
            $deps=@("/r:$dir\Microsoft.Web.WebView2.Core.dll","/r:$dir\Microsoft.Web.WebView2.Wpf.dll",'/define:EDGE')
        }else{
            Get-ChildItem "$parent\dist" | Where-Object Name -ne VesperCEF.exe | Copy-Item -Destination $dir -Recurse -Force
            foreach($name in 'CefSharp','CefSharp.Core','CefSharp.Core.Runtime','CefSharp.Wpf'){$deps+="/r:$dir\$name.dll"}
        }
        $exe="$dir\Measure$engine.exe"
        $bins[$engine]=$exe
        $assets="$parent\assets"
        $flags=@('/nologo','/noconfig','/nostdlib','/langversion:latest','/platform:x64','/target:winexe','/optimize+','/codepage:65001',"/win32icon:$assets\Vesper.ico","/resource:$assets\night.png,night.png","/resource:$assets\mist.png,mist.png","/resource:$dir\src\Shell.xaml,Shell.xaml","/resource:$assets\Vesper.ico,Vesper.ico")
        & $csc @flags @refs @deps /define:CHECK "/out:$exe" "$dir\src\*.cs" tests\Measure.cs
        if($LASTEXITCODE){throw "Build failed for $engine"}
    }
}
$log=if($Runs.Count -eq 1 -and $Runs[0] -eq 'smoke'){'.build\checks.txt'}else{".build\comparison-$(Get-Date -Format yyyyMMdd-HHmmss).txt"}
[IO.File]::WriteAllText("$PWD\$log",'')
Write-Output $log
foreach($trial in $Runs){
    $order=if($RustOnly){'Rust'}elseif($trial -match 'cold2|warm3'){'CEF','Rust','WebView2'}elseif($trial -match 'cold3|warm1'){'Rust','WebView2','CEF'}else{'WebView2','CEF','Rust'}
    foreach($engine in $order){
        & .build\Observer.exe $log $engine $trial $bins[$engine]
        $result=$LASTEXITCODE
        $last=Get-Content $log -Tail 1
        if($result -or $last -ne "$engine $trial OK"){Get-Content $log -Tail 6;throw "Trial failed for $engine $trial"}
        Write-Output $last
        Start-Sleep -Milliseconds 1100
    }
}
