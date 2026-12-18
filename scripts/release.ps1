param([Parameter(Mandatory)][string]$Tag)
$ErrorActionPreference='Stop'
$v=(cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json).packages[0].version
if($Tag -cne "v$v" -or $Tag -cnotmatch '^v\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$'){throw 'Invalid tag'}
$commit=git rev-parse --verify "refs/tags/$Tag^{commit}"
if(!$commit -or $commit -ne (git rev-parse HEAD)){throw 'Tag and HEAD differ'}
if($env:RIGHTS_APPROVED -cne $commit){throw 'Owner must review rights and branding for this exact commit'}
$zip="dist/JohnWick-$Tag-Windows-x64.zip"
$setup="dist/JohnWick-$Tag-Setup.exe"
$artifacts=@($zip,"$zip.sha256",$setup,"$setup.sha256")
foreach($artifact in $zip,$setup){
 if((Get-FileHash $artifact).Hash -cne (Get-Content "$artifact.sha256").Split(" ")[0]){throw "Checksum mismatch for $artifact"}
}
gh release create $Tag @artifacts --draft --verify-tag --title "John Wick $Tag" --notes-file CHANGELOG.md
if($LASTEXITCODE){throw 'Draft failed'}
$download="target/review-$Tag"
gh release download $Tag --dir $download
if($LASTEXITCODE){throw 'Download failed'}
foreach($file in $artifacts){
 if((Get-FileHash $file).Hash -ne (Get-FileHash (Join-Path $download (Split-Path $file -Leaf))).Hash){throw 'Upload mismatch'}
}
