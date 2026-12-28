param([string[]]$Runs=@('low','ram','onNew','onAgain','offNew','offAgain','offNew2','offAgain2','onNew2','onAgain2','onNew3','onAgain3','offNew3','offAgain3'),
      [switch]$LocalProfile)
$ErrorActionPreference='Stop'
. .\build.ps1 -Stage
& $csc @flags @refs /define:CHECK /out:.stage\Audit.exe src\*.cs tests\Audit.cs
if($LASTEXITCODE){throw 'Audit build failed'}
$work=$PWD.Path
if($LocalProfile){
    $work=Join-Path ([Environment]::GetFolderPath('LocalApplicationData')) 'VesperBench'
    New-Item -ItemType Directory -Path "$work\.build" -Force | Out-Null
}
$root=Join-Path "$work\.build" ("audit-"+[guid]::NewGuid().ToString('N'))
$previous=@($env:AUDIT_MODE,$env:AUDIT_LOG,$env:AUDIT_PATH)
try {
    $env:AUDIT_LOG=$root+'.txt'
    Write-Output $env:AUDIT_LOG
    foreach($run in $Runs) {
        if($run -cnotmatch '^(low|ram|control|(on|off|now)(New|Again)[0-9]*)$'){throw 'Unknown audit mode'}
        $env:AUDIT_MODE=$run
        $env:AUDIT_PATH=$root+'-'+($run -replace 'New|Again','')
        if ($run -match 'Again' -and !(Test-Path "$env:AUDIT_PATH\WebView")){throw "Missing initial run for $run"}
        $p=Start-Process -FilePath "$PWD\.stage\Audit.exe" -WindowStyle Hidden -WorkingDirectory $work -PassThru
        if(!$p.WaitForExit(80000)){$p.Kill();throw "Audit timeout for $run"}
        Get-Content -LiteralPath $env:AUDIT_LOG -Tail 2
        if($p.ExitCode){throw "Failed run $run"}
        Start-Sleep -Milliseconds 1300
    }
} finally {
    if($LocalProfile -and (Test-Path -LiteralPath $env:AUDIT_LOG)){
        Copy-Item -LiteralPath $env:AUDIT_LOG -Destination .build
    }
    $env:AUDIT_MODE,$env:AUDIT_LOG,$env:AUDIT_PATH=$previous
    Remove-Item -LiteralPath .stage\Audit.exe
}
