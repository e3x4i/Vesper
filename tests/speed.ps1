param([switch]$LocalProfile)
$ErrorActionPreference='Stop'
. .\build.ps1 -Stage
& $csc @flags @refs /define:CHECK /out:.stage\Speed.exe src\*.cs tests\Speed.cs
if ($LASTEXITCODE) {throw 'Speed build failed'}
$work=$PWD.Path
if($LocalProfile){
    $work=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'VesperBench'
    New-Item -ItemType Directory -Path "$work\.build" -Force | Out-Null
}
foreach ($i in 1..3) {
    $p=Start-Process -FilePath "$PWD\.stage\Speed.exe" -WindowStyle Hidden -WorkingDirectory $work -PassThru
    if(!$p.WaitForExit(45000)) { $p.Kill(); throw "Speed timeout, run $i" }
    $line=Get-Content "$work\.build\speed.txt" -Tail 1
    Write-Output $line
    if($LocalProfile){Add-Content -LiteralPath .build\speed-local.txt -Value $line}
    if($p.ExitCode){throw "Speed run $i failed"}
}
Remove-Item -LiteralPath .stage\Speed.exe
