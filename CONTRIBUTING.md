# Contributing to John Wick

You can help by reporting a reproducible bug, testing a level, improving the guide or submitting a focused change. Follow the [code of conduct](CODE_OF_CONDUCT.md). Original code contributions use the [MIT license](LICENSE). For artwork, writing and third-party materials, see [licensing and attribution](docs/LICENSING.md).

## Report a bug or suggest a feature

Use the repository’s **Bug report** or **Feature request** issue template. If you do not have repository access, send the same details to the maintainer privately. Follow [SECURITY.md](SECURITY.md) for security concerns.

For a bug, copy this checklist and fill in the relevant details.

- Game version, Windows version and display resolution
- Chapter, mission, sector, difficulty and whether you loaded a save
- Input device, relevant key bindings and auto-aim setting
- Shortest steps that reproduce the issue
- Expected result, actual result and how often it happens
- A screenshot or short log excerpt with personal information removed

For example, an aiming report should say which enemy was closer, what blocked the shot, whether precision was active and which movement and fire buttons were held. For a feature request, describe the player’s problem and one way to tell whether the change solves it.

Logs and F12 screenshots live under `%LOCALAPPDATA%\amitcando\JohnWick` in `logs` and `screenshots`. Redact local paths and account names. Keep saves, credentials and signing material out of issues and commits.

## Set up the project

Use Windows x64 with Git, PowerShell 7, Rustup, Visual Studio C++ x64 build tools and the Windows SDK. Start in the repository root. The setup script reads the Rust version from `rust-toolchain.toml` and fetches the locked dependencies.

```powershell
git switch -c fix/exit-prompt
./scripts/setup.ps1
./scripts/test.ps1
./scripts/build.ps1
./target/release/JohnWick.exe
```

Use a branch name that describes your change. The example assumes a Git checkout. If you only have the source ZIP, you can skip the Git command and build from the extracted folder. See [Windows setup](docs/BUILDING.md) for packaging details.

## Find the right files

| Area | Implementation | Useful checks |
|---|---|---|
| Combat, targeting and exits | [Combat](src/combat/mod.rs), [physics](src/physics/mod.rs) | [Combat tests](tests/combat.rs) |
| Input and menu navigation | [Controls](src/controls.rs), [pointer](src/pointer.rs), [UI](src/ui.rs) | Control unit tests and packaged smoke run |
| Dog behavior and sound | [Companion](src/companion.rs), [audio](src/audio.rs) | [Companion tests](tests/companion.rs) and audio unit tests |
| Story, objectives and maps | [Campaign files](content/chapters), [loader](src/chapters/mod.rs) | [Mission tests](tests/missions.rs), [progression tests](tests/progression.rs) |
| Saves and settings | [Persistence](src/persistence.rs) | [Save tests](tests/persistence.rs), [settings tests](tests/settings.rs) |
| Artwork and player help | [Art](src/art.rs), [help panel](src/help.rs) | Compare the affected screens and [controls guide](docs/CONTROLS.md) |

Discuss major gameplay, save-format or dependency changes before implementation. Keep gameplay offline and the simulation reproducible. For new settings, test loading an older settings file. For campaign changes, preserve chapter ordering and follow the [map and story guide](docs/CHAPTER_DEVELOPMENT.md).

## Test the change

Start with a focused test. For example, use `cargo test --locked --test combat` for an exit-door fix. Add a regression case that reproduces the original failure. For code changes, run the full checks before opening a pull request.

```powershell
cargo fmt --all
./scripts/test.ps1
./scripts/build.ps1
git diff --check
```

The test script checks formatting, compiles the workspace, runs Clippy with warnings treated as errors, runs the tests and checks required assets. Play through the changed behavior too. Distinguish simulated input from checks performed with a physical device.

- **Visual changes** — Attach before and after images. Use F12 for an individual screen. For the scripted gallery, run the command below from the repository root. It overwrites captures in `screenshots`. Review the diff and include only relevant images.
- **Performance changes** — Compare release builds on the same PC at the same resolution. Record CPU, GPU, average FPS and 99th-percentile frame time using the [benchmark instructions](README.md#performance). For combat slowdowns, also describe the encounter.
- **Packaging changes** — Run `./scripts/package.ps1` from a checkout with no same-version output in `dist`. Confirm that the staged and extracted launch checks pass.
- **Documentation changes** — Preview the Markdown, check links with exact filename casing and verify that instructions and screenshots match the game.

```powershell
Start-Process -FilePath (Resolve-Path ./target/release/JohnWick.exe) -WorkingDirectory (Resolve-Path ./screenshots) -ArgumentList '--capture' -Wait
```

## Open a pull request

Use a short title describing the player-visible change. Include the issue reference, what changed, how to verify it and any remaining gaps. Use this checklist before requesting review.

- [ ] Kept the change focused and described its impact on saves and settings.
- [ ] Listed commands run, results and any manual checks still needed.
- [ ] Updated player instructions and relevant screenshots when behavior changed.
- [ ] Recorded new asset sources, permissions and modifications in [the asset inventory](docs/LICENSING.md#asset-inventory). Documented dependency changes in [the dependency inventory](docs/DEPENDENCIES.md).
- [ ] Checked the staged diff for personal data, local paths, build outputs and unrelated changes.

Release approvals, signing and publication follow the separate [release checklist](docs/RELEASE.md).
