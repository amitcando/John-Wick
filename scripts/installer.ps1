param([string]$Compiler, [string]$SigningThumbprint)
$ErrorActionPreference='Stop'
$version=(cargo metadata --no-deps --locked --format-version 1 | ConvertFrom-Json).packages[0].version
if($LASTEXITCODE -or $version -notmatch '^\d+\.\d+\.\d+$'){throw 'Expected a numeric release version'}
if(!$Compiler){
    $Compiler=@(
        (Get-Command ISCC.exe -ErrorAction SilentlyContinue).Source
        "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    ) | Where-Object {$_ -and (Test-Path -LiteralPath $_)} | Select-Object -First 1
}
if(!$Compiler){throw 'Install Inno Setup 6 or pass -Compiler with the path to ISCC.exe'}
$name="JohnWick-v$version"
$setup="$PWD\dist\$name-Setup.exe"
$zip="$PWD\dist\$name-Windows-x64.zip"
if((Test-Path $setup) -or (Test-Path "$setup.sha256")){throw 'Archive the existing setup and its checksum first'}
if((Get-FileHash $zip).Hash -ne (Get-Content "$zip.sha256").Split(' ')[0]){throw 'Windows ZIP checksum failed'}
$work=Join-Path $PWD "target/installer-$([guid]::NewGuid())"
Expand-Archive -LiteralPath $zip -DestinationPath $work
$payload=Join-Path $work "$name-Windows-x64"
if((Get-Item "$payload/JohnWick.exe").VersionInfo.ProductVersion -ne $version){throw 'Game version mismatch'}
foreach($doc in 'LICENSE','LICENSING','NOTICES','README','CONTROLS'){
    if(!(Test-Path -LiteralPath "$payload/$doc.txt")){throw "Missing $doc.txt. Rebuild the Windows ZIP."}
}
& $Compiler /Qp "/DGameVersion=$version" "/DPayload=$payload" "$PWD\scripts\installer.iss"
if($LASTEXITCODE -or !(Test-Path $setup)){throw 'Installer compilation failed'}
if($SigningThumbprint){
    signtool sign /sha1 $SigningThumbprint /fd SHA256 $setup
    if($LASTEXITCODE -or (Get-AuthenticodeSignature $setup).Status -ne 'Valid'){throw 'Signing failed'}
}
$hash=(Get-FileHash $setup).Hash
"$hash  $name-Setup.exe" | Set-Content "$setup.sha256" -Encoding ascii
Write-Output "$setup $hash"
