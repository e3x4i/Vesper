$ErrorActionPreference='Stop'
$root='cef_binary_158.0.7+g8900448+chromium-158.0.8127.108_windows64_minimal'
$dir="$PSScriptRoot\.build\cef066"
$archive="$dir\cef.tar.bz2"
New-Item -ItemType Directory -Force "$dir\runtime\locales"|Out-Null
if(!(Test-Path $archive)){
    $url="https://github.com/anomalyco/cef-builds/releases/download/158.0.7%2Bg8900448%2Bchromium-158.0.8127.108/$root.tar.bz2"
    curl.exe -fsSL --retry 2 -o $archive $url
    if($LASTEXITCODE){throw 'CEF download failed'}
}
if((Get-FileHash $archive).Hash -ne 'c489f316efc1eab60e2d3c7b5af6b6431d1216581d21dfd0e54ff6e6248e32a7'){throw 'CEF archive SHA256 mismatch'}
$files=@('Release/libcef.dll','Release/chrome_elf.dll','Release/d3dcompiler_47.dll','Release/dxcompiler.dll','Release/v8_context_snapshot.bin','Release/vk_swiftshader.dll','Release/vk_swiftshader_icd.json','Release/vulkan-1.dll','Release/bootstrap.exe','Resources/icudtl.dat','Resources/resources.pak','Resources/chrome_100_percent.pak','Resources/chrome_200_percent.pak','Resources/locales/en-US.pak','LICENSE.txt','CREDITS.html')
$paths=$files|ForEach-Object {"$root/$_"}
tar.exe -xf $archive -C $dir @paths
if($LASTEXITCODE){throw 'CEF extraction failed'}
foreach($file in $files){
    $dest=switch ($file){
        'LICENSE.txt' {'CEF-LICENSE.txt'}
        'Resources/locales/en-US.pak' {'locales/en-US.pak'}
        default {Split-Path $file -Leaf}
    }
    Copy-Item -LiteralPath "$dir\$root\$file" -Destination "$dir\runtime\$dest" -Force
}
(Get-FileHash "$dir\runtime\libcef.dll").Hash
