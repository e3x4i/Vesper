param([switch]$Stage,[switch]$Check,[switch]$Bench,[switch]$StaticOnly,[switch]$Setup)
$ErrorActionPreference='Stop'
Set-Location $PSScriptRoot
$portable="$PWD\..\Vesper-Rust\.build\rustup\toolchains\stable-x86_64-pc-windows-msvc\bin"
if(Test-Path "$portable\cargo.exe"){$env:PATH="$portable;$env:PATH"}
$env:CARGO_HOME="$PWD\.build\cargo"
$env:CARGO_BUILD_JOBS='1'
$target=if($Stage -or $Check -or $Bench){'.stage'}else{'dist'}
New-Item -ItemType Directory -Force -Path "$target\images",.build | Out-Null
function Build-VesperRust([string]$name,[string[]]$features,[string]$bin='vesper-rust'){
    cargo build --release --locked --bin $bin @features
    if($LASTEXITCODE){throw "Rust build failed ($bin)"}
    Copy-Item "target\release\$bin.exe" "$target\$name.exe" -Force
}
Build-VesperRust VesperRust @()
Copy-Item assets\*.png -Destination "$target\images" -Force
Copy-Item assets\WebView2*.txt -Destination $target -Force
if($Setup -or $Check -or (!$Stage -and !$Bench)){
    Build-VesperRust 'Vesper-Setup-0.4.2' @('--features','setup') 'vesper-setup'
}
if($Check -or $Bench){Build-VesperRust MeasureRust @('--features','bench')}
if($Check){
    node --check ui\view.js
    if($LASTEXITCODE){throw 'Invalid UI script'}
    node --check ui\eligible.js
    if($LASTEXITCODE){throw 'Invalid eligible script'}
    cargo test --locked --release
    if($LASTEXITCODE){throw 'Unit tests failed'}
    $tmpDir=Join-Path ([IO.Path]::GetTempPath()) "vesper-setup-test-$PID"
    try{
        $p=Start-Process -FilePath "$target\Vesper-Setup-0.4.2.exe" -ArgumentList @('--test-install',$tmpDir) -Wait -PassThru
        if($p.ExitCode -ne 0 -or !(Test-Path "$tmpDir\VesperRust.exe") -or !(Test-Path "$tmpDir\images\mist.png")){throw "Installer test-install failed (exit=$($p.ExitCode))"}
        $p=Start-Process -FilePath "$target\Vesper-Setup-0.4.2.exe" -ArgumentList @('--test-uninstall',$tmpDir) -Wait -PassThru
        if($p.ExitCode -ne 0 -or (Test-Path "$tmpDir\VesperRust.exe")){throw "Installer test-uninstall failed (exit=$($p.ExitCode))"}
    } finally {
        if(Test-Path $tmpDir){Remove-Item $tmpDir -Recurse -Force -ErrorAction SilentlyContinue}
    }
    'Release build, installer, script syntax and Rust unit tests OK' | Set-Content .build\checks.txt
    if(!$StaticOnly){& .\tests\memory.ps1 -Runs smoke}
    Get-Content .build\checks.txt
}


