param([switch]$Check,[switch]$Bench,[switch]$Setup,[string[]]$Runs=@('smoke','saver','saver50'))
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot

# Reuse existing Rust toolchain and Cargo cache from Vesper-Rust-0.4.2 (zero downloads!)
$portable="$PWD\..\Vesper-Rust\.build\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin"
if(Test-Path "$portable\cargo.exe"){$env:PATH="$portable;$env:PATH"}
$env:CARGO_HOME="$PWD\..\Vesper-Rust-0.4.2\.build\cargo"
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
Copy-Item $bootstrap "$stage\VesperCEF.exe" -Force
Copy-Item target\release\vesper_cef.dll "$stage\VesperCEF.dll" -Force
Copy-Item assets\*.png -Destination "$stage\images" -Force
Copy-Item assets\*.jpg -Destination "$stage\images" -Force
node --check ui\view.js
if($LASTEXITCODE){throw 'Invalid UI script'}
node --check ui\eligible.js
if($LASTEXITCODE){throw 'Invalid eligible script'}

# Copy ONLY native CEF runtime files from Vesper-CEF\dist (no CefSharp / no .NET!)
$cefDist="$PWD\..\Vesper-CEF\dist"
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
    cargo build --release --offline --bin vesper-setup
    if($LASTEXITCODE){throw 'Vesper-Setup build failed'}
    $payload="$PWD\.build\payload.zip"
    if(Test-Path $payload){Remove-Item $payload -Force}
    Push-Location $stage
    try{
        $items=(Get-ChildItem -Name | Where-Object { $_ -ne 'VesperRustCEF.exe' })
        & tar.exe -a -c -f $payload @items
        if($LASTEXITCODE){throw 'Failed to pack payload.zip'}
    } finally { Pop-Location }
    New-Item -ItemType Directory -Force -Path "$PWD\dist" | Out-Null
    $outExe="$PWD\dist\Vesper-Setup-0.6.0.exe"
    $out=[IO.File]::Create($outExe)
    try{
        foreach($part in @("$PWD\target\release\vesper-setup.exe",$payload)){
            $in=[IO.File]::OpenRead($part)
            try{ $in.CopyTo($out) } finally { $in.Dispose() }
        }
    } finally { $out.Dispose() }
    $mb=[Math]::Round((Get-Item $outExe).Length / 1MB, 1)
    Write-Output "SETUP_OK $outExe ($mb MiB)"
}

if($Check -or $Bench){
    cargo test --release --offline --lib
    if($LASTEXITCODE){throw 'Unit tests failed'}
    $csc=& $vswhere -latest -products '*' -find 'MSBuild\**\Bin\Roslyn\csc.exe' | Select-Object -First 1
    if(!$csc){throw 'Install Roslyn from Visual Studio Build Tools'}
    & $csc /nologo /optimize+ /out:.build\Observer.exe ..\Vesper-Rust-0.4.2\tests\Observer.cs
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
