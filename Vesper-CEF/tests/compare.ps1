param([string[]]$Runs=@('cold1','cold2','cold3','warm1','warm2','warm3','load'))
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
. .\build.ps1 -Stage -Bench
$base=(Resolve-Path ..).Path
if([Reflection.AssemblyName]::GetAssemblyName("$base\dist\Vesper.exe").Version.ToString() -ne '0.4.1.0'){throw 'Expected adjacent Vesper 0.4.1'}
$edge=New-Item -ItemType Directory -Force -Path .build\reference
Copy-Item "$base\src\*.cs","$base\src\Shell.xaml","$base\dist\*.dll" -Destination $edge.FullName -Force
$edgeRefs=@($refs | Where-Object {$_ -notmatch 'CefSharp'})
$edgeRefs+="/r:$edge\Microsoft.Web.WebView2.Core.dll","/r:$edge\Microsoft.Web.WebView2.Wpf.dll"
$edgeFlags=$flags -replace 'src\\Shell.xaml','.build\reference\Shell.xaml'
& $csc @edgeFlags @edgeRefs /define:CHECK /define:EDGE "/out:$edge\MeasureEdge.exe" .build\reference\*.cs tests\Measure.cs
if($LASTEXITCODE){throw 'Reference build failed'}
$log="$env:LOCALAPPDATA\VesperBench\Compare\results.txt"
$report=".build\comparison-$(Get-Date -Format yyyyMMdd-HHmmss).txt"
Write-Output $report
$previous=$env:VESPER_TRIAL
try{
    foreach($trial in $Runs){
        $env:VESPER_TRIAL=$trial
        $order=@("$edge\MeasureEdge.exe","$PWD\.stage\MeasureCEF.exe")
        if($trial -match '(cold2|warm1|warm3)'){[array]::Reverse($order)}
        foreach($exe in $order) {
            $before=if(Test-Path $log){@(Get-Content $log).Count}else{0}
            $p=Start-Process -FilePath $exe -WindowStyle Hidden -WorkingDirectory $PWD.Path -PassThru
            if(!$p.WaitForExit(180000)){throw "Timeout $exe"}
            $lines=@(Get-Content $log | Select-Object -Skip $before)
            $lines | Add-Content $report
            $lines | Where-Object {$_ -match 'first=|FAIL|state=|wake='}
            if($p.ExitCode -or $lines[-1] -notmatch ' OK$'){throw "Trial failed $exe"}
            Start-Sleep -Milliseconds 1200
        }
    }
}finally{$env:VESPER_TRIAL=$previous}
