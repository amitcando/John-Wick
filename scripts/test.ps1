$ErrorActionPreference='Stop'
cargo fmt --all -- --check
if($LASTEXITCODE){throw 'Formatting'}
cargo check --workspace --locked
if($LASTEXITCODE){throw 'Check'}
cargo clippy --workspace --all-targets --locked -- -D warnings
if($LASTEXITCODE){throw 'Lint'}
cargo test --workspace --locked
if($LASTEXITCODE){throw 'Tests'}
foreach($file in 'assets/icons/contract.ico','assets/characters/field.txt','assets/characters/vale.txt'){
 if((Get-Item $file).Length -lt 64){throw "Missing asset $file"}
}
