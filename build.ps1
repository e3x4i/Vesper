param([switch]$Check,[switch]$Bench,[switch]$Setup,[string[]]$Runs=@('smoke','saver','saver50'))
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot

# Reuse existing Rust toolchain and Cargo cache from Vesper-Rust-0.4.2 (zero downloads!)
$portable="$PWD\..\Vesper-Rust\.build\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin"
if(Test-Path "$portable\cargo.exe"){$env:PATH="$portable;$env:PATH"}
if(!$env:CARGO_HOME){$env:CARGO_HOME="$PWD\..\Vesper-Rust-0.4.2\.build\cargo"}
$env:CARGO_BUILD_JOBS='1'

# Locate MSVC environment via VsDevCmd for cl.exe / lib.exe
$vswhere="$([Environment]::GetFolderPath('ProgramFilesX86'))\Microsoft Visual Studio\Installer\vswhere.exe"
$vcPath=& $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if(!$vcPath){throw 'Install Visual Studio C++ Build Tools'}
$vsdev="$vcPath\Common7\Tools\VsDevCmd.bat"
cmd /c "`"$vsdev`" -arch=x64 -host_arch=x64 >nul && set" | ForEach-Object {
    if($_ -match '^([^=]+)=(.*)$'){ [Environment]::SetEnvironmentVariable($matches[1], $matches[2], 'Process') }
}

cargo build --release --offline --lib
if($LASTEXITCODE){throw 'Vesper-Rust-CEF library build failed'}

$stage="$PWD\.stage"
New-Item -ItemType Directory -Force -Path "$stage\images",.build | Out-Null
$bootstrap="$PWD\.build\cef_bootstrap\bootstrap.exe"
if(!(Test-Path $bootstrap)){throw "Missing $bootstrap (CEF sandbox bootstrap)"}
if(!('VesperIcon' -as [type])){Add-Type -Path "$PWD\tests\VesperIcon.cs"}
$launcher="$PWD\.build\VesperLauncher.exe"
Copy-Item $bootstrap $launcher -Force
[VesperIcon]::Embed($launcher,"$PWD\assets\Vesper.ico")
Copy-Item $launcher "$stage\VesperCEF.exe" -Force
Copy-Item target\release\vesper_cef.dll "$stage\VesperCEF.dll" -Force
Copy-Item assets\*.png -Destination "$stage\images" -Force
Copy-Item assets\*.jpg -Destination "$stage\images" -Force
node --check ui\view.js
if($LASTEXITCODE){throw 'Invalid UI script'}
node --check ui\eligible.js
if($LASTEXITCODE){throw 'Invalid eligible script'}

# Copy ONLY native CEF runtime files from Vesper-CEF\dist (no CefSharp / no .NET!)
$cefDist=if($env:VESPER_CEF_RUNTIME){$env:VESPER_CEF_RUNTIME}else{"$PWD\..\Vesper-CEF\dist"}
if(!(Test-Path "$cefDist\libcef.dll")){throw "Missing $cefDist\libcef.dll"}
$nativeFiles=@(
    'libcef.dll','chrome_elf.dll','d3dcompiler_47.dll','dxcompiler.dll',
    'icudtl.dat','resources.pak','chrome_100_percent.pak','chrome_200_percent.pak',
    'v8_context_snapshot.bin','vk_swiftshader.dll','vk_swiftshader_icd.json','vulkan-1.dll',
    'CEF-LICENSE.txt'
)
foreach($f in $nativeFiles){
    $src=Join-Path $cefDist $f
    $dst=Join-Path $stage $f
    if((Test-Path $src) -and !(Test-Path $dst)){ Copy-Item $src $dst -Force }
}
if(!(Test-Path "$stage\locales")){
    Copy-Item "$cefDist\locales" "$stage\locales" -Recurse -Force
}

if($Setup){
    New-Item -ItemType Directory -Force -Path "$PWD\dist" | Out-Null
    $ver = ([regex]::Match((Get-Content "$PWD\Cargo.toml" -Raw), 'version\s*=\s*"([^"]+)"')).Groups[1].Value
    $payload="$PWD\dist\Vesper-$ver-win64.zip"
    if(Test-Path $payload){Remove-Item $payload -Force}
    Push-Location $stage
    try{
        $items=(Get-ChildItem -Name | Where-Object { $_ -ne 'VesperRustCEF.exe' })
        & tar.exe -a -c -f $payload @items
        if($LASTEXITCODE){throw 'Failed to pack payload zip'}
    } finally { Pop-Location }
    $payloadSha=(Get-FileHash -LiteralPath $payload -Algorithm SHA256).Hash.ToLowerInvariant()
    $env:VESPER_PAYLOAD_SHA256=$payloadSha
    cargo build --release --offline --bin vesper-setup
    if($LASTEXITCODE){throw 'Vesper-Setup build failed'}
    $outExe="$PWD\dist\Vesper-Setup-$ver.exe"
    Copy-Item "$PWD\target\release\vesper-setup.exe" $outExe -Force
    $exeSha=(Get-FileHash -LiteralPath $outExe -Algorithm SHA256).Hash.ToLowerInvariant()
    $exeMb=[Math]::Round((Get-Item $outExe).Length / 1MB, 2)
    $zipMb=[Math]::Round((Get-Item $payload).Length / 1MB, 1)

    # Also archive each release into its own versioned folder releases\<ver>\
    $relDir="$PWD\releases\$ver"
    $portDir="$relDir\Vesper-$ver-portable"
    New-Item -ItemType Directory -Force -Path $relDir | Out-Null
    if(Test-Path $portDir){ Remove-Item $portDir -Recurse -Force }
    New-Item -ItemType Directory -Force -Path $portDir | Out-Null
    Get-ChildItem -LiteralPath $stage | Where-Object { $_.Name -ne 'VesperRustCEF.exe' } | ForEach-Object {
        Copy-Item -LiteralPath $_.FullName -Destination $portDir -Recurse -Force
    }
    Copy-Item $outExe "$relDir\Vesper-Setup-$ver.exe" -Force
    Copy-Item $payload "$relDir\Vesper-$ver-win64.zip" -Force
    @(
        "$exeSha  Vesper-Setup-$ver.exe"
        "$payloadSha  Vesper-$ver-win64.zip"
    ) | Set-Content -LiteralPath "$relDir\SHA256SUMS.txt" -Encoding ASCII

    Write-Output "SETUP_OK $outExe ($exeMb MiB, online) + $payload ($zipMb MiB, sha256=$payloadSha) -> $relDir"
}

if($Check -or $Bench){
    cargo test --release --offline --lib
    if($LASTEXITCODE){throw 'Unit tests failed'}
    $csc=& $vswhere -latest -products '*' -find 'MSBuild\**\Bin\Roslyn\csc.exe' | Select-Object -First 1
    if(!$csc){throw 'Install Roslyn from Visual Studio Build Tools'}
    & $csc /nologo /optimize+ /out:.build\Observer.exe tests\Observer.cs
    if($LASTEXITCODE){throw 'Observer build failed'}
    $log=".build\memory-$(Get-Date -Format yyyyMMdd-HHmmss).txt"
    $toRun=if($Bench){$Runs}else{@('smoke')}
    foreach($trial in $toRun){
        Write-Output "Starting $trial"
        & .build\Observer.exe $log RustCef050 $trial .stage\VesperCEF.exe
        if($LASTEXITCODE -or (Get-Content $log -Tail 1) -ne "Rust $trial OK"){
            Get-Content $log -Tail 10
            throw "Failed $trial"
        }
    }
    Get-Content $log
}
