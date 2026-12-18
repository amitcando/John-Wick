param([Parameter(Mandatory)][string]$Source)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
New-Item -ItemType Directory -Force target | Out-Null
$original=[Drawing.Bitmap]::new((Resolve-Path -LiteralPath $Source).Path)
try {
    foreach($size in 16,32,48,64,128,256){
        $bitmap=[Drawing.Bitmap]::new($size,$size)
        $graphics=[Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.InterpolationMode=[Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.PixelOffsetMode=[Drawing.Drawing2D.PixelOffsetMode]::Half
            $graphics.DrawImage($original,0,0,$size,$size)
            $stream=[IO.File]::Create("$PWD/target/icon-$size.rgba")
            try {
                for($y=0;$y -lt $size;$y++){
                    for($x=0;$x -lt $size;$x++){
                        $p=$bitmap.GetPixel($x,$y)
                        $stream.WriteByte($p.R)
                        $stream.WriteByte($p.G)
                        $stream.WriteByte($p.B)
                        $stream.WriteByte(255)
                    }
                }
            } finally { $stream.Dispose() }
        } finally { $graphics.Dispose(); $bitmap.Dispose() }
    }
} finally { $original.Dispose() }
rustc --edition 2024 scripts/icon.rs -o target/app-icon.exe
if($LASTEXITCODE){throw 'Icon generator compilation failed'}
./target/app-icon.exe
if($LASTEXITCODE){throw 'Icon generation failed'}
