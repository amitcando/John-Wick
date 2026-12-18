# Build on Windows

Install Git, PowerShell 7, Visual Studio C++ x64 build tools with Windows SDK and rustup for the MSVC host. Run from the checkout root.

```powershell
./scripts/setup.ps1
./scripts/test.ps1
./scripts/build.ps1
./target/release/JohnWick.exe
./scripts/package.ps1
```

Rust 1.100.1 is pinned. The lockfile resolves Bevy App/ECS 0.16.1, Macroquad 0.4.16 and gilrs 0.11.2. Use scripts/build.ps1 for packaging. It remaps local Rust source paths before compilation. The package build uses optimization level 3, stripped debug info and parallel code generation. Compare thin LTO and one codegen unit against this baseline before changing stable release settings. No size or speed benefit has been assumed.

PowerShell 7 is needed for relative path APIs. The packaging script refuses to replace an existing staged folder. Archive the staged folder, ZIP and checksum outside dist before rebuilding the same version. The packaged README comes from docs/PLAYER.txt. scripts/notices.ps1 reads the cached dependencies fetched by setup.ps1.

The Windows launcher uses the checked-in assets/icons/contract.ico. No original photo is needed to build. To intentionally replace the icon, run ./scripts/icon.ps1 -Source path/to/logo.jpg and rebuild.

## Windows installer

Install Inno Setup 6.7 or later in the 6.x series. After packaging, run the following command in PowerShell 7.

```powershell
./scripts/installer.ps1
```

The script checks the portable ZIP and builds a self-contained Setup EXE and SHA-256 file in dist. Pass -Compiler to select a nonstandard ISCC.exe location. The optional -SigningThumbprint requires signtool and a matching certificate.

Setup adds a Start menu entry and an optional desktop shortcut. The default game directory is %LOCALAPPDATA%\Programs\amitcando\JohnWick. Uninstalling leaves the separate player profile in place.

## Packaging on GitHub Actions

The hosted Windows jobs use `./scripts/package.ps1 -Headless`. The staged and extracted executables both run `--smoke-headless` before the window, controller and audio systems start. The check reads the campaign beside the executable, validates sector reachability, exercises moving fire and tests the exit input after clearing hostiles. Any failure or missing completion log fails packaging.

On a Windows desktop, run `./scripts/package.ps1` without the switch to exercise the rendered menus, chapter transitions, input and audio initialization. Use a separate output directory or archive the previous package before retesting the same version. A headless pass does not establish that graphics or audio devices work.
