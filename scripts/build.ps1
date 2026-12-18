$ErrorActionPreference='Stop'
# Rust embeds source locations in panic messages, even in stripped executables.
$previous=$env:CARGO_ENCODED_RUSTFLAGS
$flags=@()
if($previous){$flags+=$previous}
elseif($env:RUSTFLAGS){$flags+=$env:RUSTFLAGS -split '\s+'}
if($env:USERPROFILE){$flags+="--remap-path-prefix=$env:USERPROFILE=/home/build"}
$flags+="--remap-path-prefix=$PWD=/workspace"
try {
    $env:CARGO_ENCODED_RUSTFLAGS=$flags -join [char]31
    cargo build --release --locked
    if($LASTEXITCODE){throw 'Release build failed'}
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS=$previous
}
