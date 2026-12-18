param([string]$SigningThumbprint, [switch]$Headless)
$ErrorActionPreference='Stop'
$meta=cargo metadata --no-deps --locked --format-version 1 | ConvertFrom-Json
if($LASTEXITCODE){throw 'Invalid manifest'}
$v=$meta.packages[0].version
$name="JohnWick-v$v-Windows-x64"
if((Test-Path "dist/$name") -or (Test-Path "dist/$name.zip") -or (Test-Path "dist/$name.zip.sha256")){throw 'Build output already exists. Archive it before repackaging.'}
$work=Join-Path $PWD "target/pack $([guid]::NewGuid())"
$stage=Join-Path $work $name
New-Item -ItemType Directory -Force $stage,dist | Out-Null
$exe=Join-Path $stage 'JohnWick.exe'
Copy-Item target/release/JohnWick.exe $exe
if((Get-Item $exe).VersionInfo.ProductVersion -ne $v){throw 'Stale binary'}
# Fail before packaging an executable built directly with unremapped local paths.
$bytes=[IO.File]::ReadAllBytes($exe)
if($env:USERPROFILE -and [Text.Encoding]::UTF8.GetString($bytes).Contains($env:USERPROFILE)){
    throw 'Private build paths detected. Rebuild with scripts/build.ps1.'
}
if($SigningThumbprint){
 signtool sign /sha1 $SigningThumbprint /fd SHA256 $exe
 if($LASTEXITCODE -or (Get-AuthenticodeSignature $exe).Status -ne 'Valid'){throw 'Signature failed'}
}
foreach($dir in 'assets','content'){
 foreach($f in Get-ChildItem $dir -File -Recurse){
 $rel=[IO.Path]::GetRelativePath($PWD.Path,$f.FullName)
 if($rel -notmatch '^(assets[\\/]characters[\\/](field|vale)\.txt|assets[\\/]icons[\\/]contract\.ico|content[\\/].+\.ron)$'){throw "Unexpected resource $rel"}
 if($rel -match '^assets[\\/]icons[\\/]contract\.ico$'){continue} # Embedded in the EXE only
 $dest=Join-Path $stage $rel
 New-Item -ItemType Directory -Force (Split-Path $dest) | Out-Null
 Copy-Item -LiteralPath $f.FullName -Destination $dest
 }}
Copy-Item docs/PLAYER.txt (Join-Path $stage 'README.txt')
./scripts/notices.ps1 -OutputFile (Join-Path $stage 'NOTICES.txt')
Copy-Item LICENSE (Join-Path $stage 'LICENSE.txt')
foreach($doc in 'docs/CONTROLS','CHANGELOG','docs/LICENSING','docs/DEPENDENCIES'){
 $text=Get-Content "$doc.md" -Raw
 if($doc -eq 'docs/LICENSING.md'){
     $text=$text.Replace('[MIT license](../LICENSE)','MIT license (LICENSE.txt)').Replace('[The dependency inventory](DEPENDENCIES.md)','DEPENDENCIES.txt')
 }
 $text|Set-Content (Join-Path $stage "$(Split-Path $doc -Leaf).txt") -NoNewline
}
function Test-PackagedGame([string]$Directory, [string]$Phase){
 $flag=if($Headless){'--smoke-headless'}else{'--smoke'}
 $expected=if($Headless){'Headless smoke passed:'}else{'120 frames'}
 $stderr=Join-Path $work "$Phase-stderr.txt"
 Write-Host "Checking $Phase package with $flag"
 $proc=Start-Process (Join-Path $Directory 'JohnWick.exe') -ArgumentList $flag -WorkingDirectory $work -WindowStyle Hidden -RedirectStandardError $stderr -PassThru
 if(!$proc.WaitForExit(45000)){$proc.Kill();throw "$Phase $flag timed out"}
 $proc.WaitForExit()
 $logPath=Join-Path ([IO.Path]::GetTempPath()) "JW-$($proc.Id)/logs/latest.log"
 $log=if(Test-Path -LiteralPath $logPath){Get-Content -LiteralPath $logPath -Raw}
 if($log){Write-Host $log}
 if($proc.ExitCode -ne 0 -or !$log -or !$log.Contains($expected)){
    if(Test-Path -LiteralPath $stderr){Get-Content -LiteralPath $stderr -Tail 30 | Write-Host}
    throw "$Phase $flag exited with code $($proc.ExitCode). Expected '$expected' in the game log."
 }
}
Test-PackagedGame $stage 'staged'
$zip=Join-Path $PWD "dist/$name.zip"
Compress-Archive -Path $stage -DestinationPath $zip
if((Get-Item $zip).Length -ge 2GB){throw 'Archive too large'}
$hash=(Get-FileHash $zip -Algorithm SHA256).Hash
"$hash  $name.zip" | Set-Content "$zip.sha256" -Encoding ascii
Expand-Archive $zip (Join-Path $work 'Fresh install')
$clean=Join-Path $work "Fresh install/$name"
foreach($f in Get-ChildItem $stage -Recurse -File){
 $rel=[IO.Path]::GetRelativePath($stage,$f.FullName)
 if((Get-FileHash $f.FullName).Hash -ne (Get-FileHash (Join-Path $clean $rel)).Hash){throw "Mismatch $rel"}
}
Test-PackagedGame $clean 'extracted'
if((Get-FileHash $zip).Hash -ne (Get-Content "$zip.sha256").Split(' ')[0]){throw 'Checksum mismatch'}
Copy-Item $stage dist -Recurse
Write-Output $hash
