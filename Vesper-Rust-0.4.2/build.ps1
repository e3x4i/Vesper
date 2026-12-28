param([switch]$Stage,[switch]$Check,[switch]$Bench,[switch]$StaticOnly)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$portable="$PWD\..\Vesper-Rust\.build\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin"
if(Test-Path "$portable\cargo.exe"){$env:PATH="$portable;$env:PATH"}
$env:CARGO_HOME="$PWD\.build\cargo"
$env:CARGO_BUILD_JOBS='1'
$target=if($Stage -or $Check -or $Bench){'.stage'}else{'dist'}
New-Item -ItemType Directory -Force -Path "$target\images",.build | Out-Null
function Build-VesperRust([string]$name,[string[]]$features){
    cargo build --release --locked @features
    if($LASTEXITCODE){throw 'Rust build failed'}
    Copy-Item target\release\vesper-rust.exe "$target\$name.exe" -Force
}
Build-VesperRust VesperRust @()
Copy-Item assets\*.png -Destination "$target\images" -Force
Copy-Item assets\WebView2*.txt -Destination $target -Force
if($Check -or $Bench){Build-VesperRust MeasureRust @('--features','bench')}
if($Check){
    node --check ui\view.js
    if($LASTEXITCODE){throw 'Invalid UI script'}
    node --check ui\eligible.js
    if($LASTEXITCODE){throw 'Invalid eligible script'}
    cargo test --locked --release
    if($LASTEXITCODE){throw 'Unit tests failed'}
    'Release build, script syntax and Rust unit tests OK' | Set-Content .build\checks.txt
    if(!$StaticOnly){& .\tests\memory.ps1 -Runs smoke}
    Get-Content .build\checks.txt
}


