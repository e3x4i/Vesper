param([switch]$Stage,[switch]$Check,[switch]$Bench)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
if(Test-Path .build\cargo\bin\cargo.exe){
    $env:CARGO_HOME="$PWD\.build\cargo"
    $env:RUSTUP_HOME="$PWD\.build\rustup"
    $env:PATH="$env:CARGO_HOME\bin;$env:PATH"
}
$target=if($Stage -or $Check -or $Bench){'.stage'}else{'dist'}
New-Item -ItemType Directory -Force -Path $target,.build | Out-Null
function Build-VesperRust([string]$name,[string[]]$features){
    cargo build --release --locked @features
    if($LASTEXITCODE){throw 'Rust build failed'}
    Copy-Item target\release\vesper-rust.exe "$target\$name.exe" -Force
}
Build-VesperRust VesperRust @()
Copy-Item assets\night.png,assets\WebView2*.txt -Destination $target -Force
if($Check -or $Bench){Build-VesperRust MeasureRust @('--features','bench')}
if($Check){
    & .\tests\compare.ps1 -Runs @('smoke') -RustOnly
    Get-Content .build\checks.txt
}
