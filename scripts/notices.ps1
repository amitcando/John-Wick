param([Parameter(Mandatory)][string]$OutputFile)
$ErrorActionPreference='Stop'
$graph=cargo metadata --locked --offline --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
if($LASTEXITCODE){throw 'Could not read the locked Windows dependency graph'}
$missing=@()
$sections=foreach($pkg in $graph.packages | Where-Object source | Sort-Object name,version){
    $root=Split-Path $pkg.manifest_path
    $files=@(Get-ChildItem -LiteralPath $root -File | Where-Object Name -Match '^(LICENSE|COPYING|NOTICE|UNLICENSE|COPYRIGHT)' | Sort-Object Name)
    "===== $($pkg.name) $($pkg.version) | $($pkg.license) ====="
    if(!$files.Count){
        $missing+="$($pkg.name) $($pkg.version)"
        'No root notice in this crate. Review the upstream distribution.'
    }
    foreach($file in $files){
        "--- $($file.Name) ---"
        [IO.File]::ReadAllText($file.FullName)
    }
}
@("Windows dependency notice inventory, including build dependencies.","Review outstanding for $($missing -join ', ').","Review embedded fonts and native code separately.","") + $sections | Set-Content -LiteralPath $OutputFile -Encoding utf8NoBOM
