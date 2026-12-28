param([ValidateSet('smoke','cold','warm','load50','normal','suspend','freeze','saver','saver50')][string[]]$Runs=@('normal','freeze','saver'))
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$vswhere="$([Environment]::GetFolderPath('ProgramFilesX86'))\Microsoft Visual Studio\Installer\vswhere.exe"
$csc=& $vswhere -latest -products '*' -find 'MSBuild\**\Bin\Roslyn\csc.exe' | Select-Object -First 1
if(!$csc){throw 'Install Roslyn from Visual Studio Build Tools'}
& $csc /nologo /optimize+ /out:.build\Observer.exe tests\Observer.cs
if($LASTEXITCODE){throw 'Observer build failed'}
$log=".build\memory-$(Get-Date -Format yyyyMMdd-HHmmss).txt"
foreach($trial in $Runs){
    Write-Output "Starting $trial"
    & .build\Observer.exe $log Rust042 $trial .stage\MeasureRust.exe
    if($LASTEXITCODE -or (Get-Content $log -Tail 1) -ne "Rust $trial OK"){Get-Content $log -Tail 5;throw "Failed $trial"}
    if($trial -eq 'smoke'){'WebView2 smoke test OK' | Add-Content .build\checks.txt}
}
Get-Content $log


