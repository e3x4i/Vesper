param([switch]$Check, [switch]$RestoreOnly, [switch]$Stage)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$version = '1.0.4258.31'
$hash = '56F7F4B8BF9AEE4B8EFEFBBDD4F67D5F74EBD1B100ED0806DA71BF76AF481AA9'
$outDir = if ($Stage) { '.stage' } else { 'dist' }
New-Item -ItemType Directory -Force -Path .build,$outDir | Out-Null
if (!(Test-Path .build\sdk.zip) -or (Get-FileHash .build\sdk.zip).Hash -ne $hash) {
    Invoke-WebRequest "https://api.nuget.org/v3-flatcontainer/microsoft.web.webview2/$version/microsoft.web.webview2.$version.nupkg" -OutFile .build\sdk.zip -UseBasicParsing
}
if ((Get-FileHash .build\sdk.zip).Hash -ne $hash) { throw 'WebView2 package checksum mismatch' }
function Test-VesperSdkCache {
    if (!(Test-Path ".build\$version.ready")) { return $false }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $archive=[System.IO.Compression.ZipFile]::OpenRead((Resolve-Path .build\sdk.zip).Path)
    try {
        foreach ($name in @('lib/net462/Microsoft.Web.WebView2.Core.dll',
                            'lib/net462/Microsoft.Web.WebView2.Wpf.dll',
                            'runtimes/win-x64/native/WebView2Loader.dll','LICENSE.txt','NOTICE.txt')) {
            $path=Join-Path .build\sdk $name
            if (!(Test-Path -LiteralPath $path -PathType Leaf)) { return $false }
            $stream=$archive.GetEntry($name).Open()
            try { $expected=(Get-FileHash -Algorithm SHA256 -InputStream $stream).Hash }
            finally { $stream.Dispose() }
            if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $expected) { return $false }
        }
        return $true
    } finally { $archive.Dispose() }
}
if (!(Test-VesperSdkCache)) {
    Expand-Archive .build\sdk.zip .build\sdk -Force
    Set-Content ".build\$version.ready" $hash
}
if ($RestoreOnly) { return }
$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$csc = & $vswhere -latest -products '*' -find 'MSBuild\**\Bin\Roslyn\csc.exe' | Select-Object -First 1
if (!$csc) { throw 'Install Visual Studio Build Tools with Roslyn C# compiler' }
$fx = "$env:windir\Microsoft.NET\Framework64\v4.0.30319"
$refs = @('mscorlib','System','System.Core','System.Xml','System.Runtime.Serialization','System.Drawing','System.Xaml','WPF\WindowsBase','WPF\PresentationCore','WPF\PresentationFramework') | ForEach-Object { "/r:$fx\$_.dll" }
foreach ($name in 'Core','Wpf') {
    $file="Microsoft.Web.WebView2.$name.dll"
    Copy-Item ".build\sdk\lib\net462\$file" $outDir -Force
    $refs += "/r:$outDir\$file"
}
Copy-Item .build\sdk\runtimes\win-x64\native\WebView2Loader.dll $outDir -Force
foreach ($name in 'LICENSE','NOTICE') { Copy-Item ".build\sdk\$name.txt" "$outDir\WebView2-$name.txt" -Force }
$flags=@('/nologo','/noconfig','/nostdlib','/langversion:latest','/platform:x64','/target:winexe','/optimize+','/codepage:65001','/win32icon:assets\Vesper.ico','/resource:assets\night.png,night.png','/resource:assets\mist.png,mist.png','/resource:src\Shell.xaml,Shell.xaml','/resource:assets\Vesper.ico,Vesper.ico')
& $csc @flags @refs "/out:$outDir\Vesper.exe" src\*.cs
if ($LASTEXITCODE) {throw 'Build failed'}
if ($Check) {
    & $csc @flags @refs /define:CHECK "/out:$outDir\Verify.exe" src\*.cs tests\Verify.cs
    if ($LASTEXITCODE) {throw 'Test build failed'}
    $proc=Start-Process -FilePath "$PSScriptRoot\$outDir\Verify.exe" -WindowStyle Hidden -PassThru
    if (!$proc.WaitForExit(65000)) { $proc.Kill(); throw 'Timeout' }
    Get-Content -LiteralPath .build\checks.txt
    if ($proc.ExitCode) { throw 'Tests failed' }
    Remove-Item -LiteralPath "$outDir\Verify.exe"
}
Get-Item "$outDir\Vesper.exe" | Select-Object FullName, Length

