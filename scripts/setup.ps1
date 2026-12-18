$ErrorActionPreference='Stop'
$pin=(Get-Content rust-toolchain.toml -Raw | Select-String 'channel\s*=\s*"([^"]+)"').Matches[0].Groups[1].Value
rustup toolchain install $pin --profile minimal --component rustfmt,clippy
if($LASTEXITCODE){throw 'Install the pinned Rust MSVC compiler'}
cargo fetch --locked --target x86_64-pc-windows-msvc
if($LASTEXITCODE){throw 'Dependency fetch failed'}
