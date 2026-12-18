$ErrorActionPreference='Stop'
$version=(cargo metadata --no-deps --locked --format-version 1 | ConvertFrom-Json).packages[0].version
if($LASTEXITCODE -or !$version){throw 'Cannot read version'}
$changes=git status --porcelain
if($LASTEXITCODE -or $changes){throw 'Commit or set aside local changes before exporting'}
$base="JohnWick-v$version-Source"
New-Item -ItemType Directory -Force dist | Out-Null
$zip=Join-Path $PWD "dist/$base.zip"
if((Test-Path $zip) -or (Test-Path "$zip.sha256")){throw 'Source output already exists'}
$paths=git ls-files
if($LASTEXITCODE -or !$paths){throw 'Cannot read Git index'}
$blocked=$paths | Where-Object {$_ -match '(^|/)(target|dist|saves|backups|\.git)/|(^|/)\.env|\.(log|key|pem|pfx|exe|zip|pdb|luma|wav)$'}
if($blocked){throw "Unexpected source entries $blocked"}
foreach($required in 'LICENSE','README.md','Cargo.toml','Cargo.lock','src/main.rs','.github/workflows/ci.yml'){
    if($paths -cnotcontains $required){throw "Missing source file $required"}
}
# Export only the tree so Git does not write the original commit ID into the ZIP comment.
git archive --format=zip "--prefix=$base/" "--output=$zip" 'HEAD^{tree}'
if($LASTEXITCODE){throw 'Source export failed'}
$archive=[IO.Compression.ZipFile]::OpenRead($zip)
try {
    $actual=$archive.Entries | Where-Object Name | ForEach-Object { $_.FullName.Substring($base.Length+1) }
    if(Compare-Object $paths $actual -CaseSensitive){throw 'Source manifest mismatch'}
} finally { $archive.Dispose() }
$hash=(Get-FileHash $zip -Algorithm SHA256).Hash
"$hash  $base.zip" | Set-Content "$zip.sha256" -Encoding ascii
Write-Output "$($paths.Count) tracked files verified. $hash"
