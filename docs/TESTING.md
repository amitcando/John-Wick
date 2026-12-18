# Release acceptance · 1.0.0 private build

17 December 2026 · local x86_64-pc-windows-msvc build, Rust 1.100.1. This build is for private testing. PASS describes only the check in the evidence column.

| Criterion | Result | Evidence or gap |
|---|---|---|
| Windows release build | PASS | cargo build --release --locked finished. Version resource reads John Wick 1.0.0 and JohnWick.exe. |
| Formatting | PASS | cargo fmt --all -- --check in scripts/test.ps1 |
| Clippy | PASS | cargo clippy --workspace --all-targets --locked -- -D warnings and cargo check --workspace --locked |
| Automated tests | PASS | cargo test --workspace --locked, 31 passing tests including the audio tests and all 90 sectors on every difficulty |
| Required assets present | PASS | Three required art files checked by scripts/test.ps1, all 16 content files loaded by Book, staged and extracted files compared. Scope is this build. |
| Chapter 1 from opening to ending | NOT TESTED | Opening and ending routes tested in window and encounters tested separately. No uninterrupted human playthrough through ending and credits. |
| All 30 missions completable | PASS | tests/missions.rs cleared 90 sectors in each of five modes using the Bevy schedule and gameplay inputs. Test drives stage transitions externally. |
| Boss works correctly | NOT TESTED | Walkthrough asserted the boss death flag in each chapter. Phase readability, attack fairness and recovery still need manual testing. |
| Six chapters available (supersedes lock requirement) | PASS | modes_and_cards verifies six playable entries. Window smoke checks each ending and the five Next Chapter transitions using injected completion states. |
| Main menu buttons | PASS | --smoke asserts destinations of New Game, Continue, Chapters, Achievements, Settings, Credits and Exit confirmation using synthetic pad actions. Simulated pointer clicks open the ? guide, About and Back. |
| Save and load | PASS | Save slot and Continue routes reached in smoke, migration_and_recovery compared a round trip. |
| Corruption recovery | PASS | Torn primary recovered from backup, rejected invalid replacement and decoded legacy bare RON. |
| Settings persist | PASS | bindings wrote and read back a modified Settings record. |
| Audio controls | NOT TESTED | Verified mute routing, bounded samples, fades and 180 quiet idle ticks. Physical audio output has not been evaluated by ear. |
| Key remapping | NOT TESTED | Collision rejection and persistence passed. Live changed bindings still need manual input. |
| No known progression blockers | PASS | After aligning visibility and firing samples the Normal test cleared every sector. All five modes passed with the test player. |
| No known critical crashes | PASS | Local automated runs exited normally. Limited coverage, no soak or field data. |
| Clean Windows launch | NOT TESTED | Clean extraction used the developer PC with toolchains installed. |
| Offline gameplay | NOT TESTED | No game network integration. No disconnected-machine playthrough. |
| Performance measured | PASS | 1080p test below. No minimum requirements inferred. |
| README accuracy | PASS | Reviewed local commands, limitations, chapter access, control mappings and status disclosures. |
| Genuine screenshots | PASS | --capture exported the title and After Midnight from a running Windows executable. The home, chapter, help, about and gameplay images came from the final Windows build. |
| Redistribution rights verified | BLOCKED | Font and dependency notices and creative rights not cleared. |
| Source license | PASS | The original code uses MIT. See LICENSING.md for separate asset and third-party terms. |
| GitHub Actions | PENDING | The original Windows push failed with smoke exit 101 during packaging. The revised headless workflow has only been tested locally. |
| Release ZIP tested | PASS | scripts/package.ps1 ran 120 frames staged in 2.240 s and freshly extracted in 2.680 s. All exited 0. Extraction and working paths differed and contained spaces. |
| SHA-256 verified | PASS | ZIP rehashed against sidecar and checked independently. Each build ships with its own checksum. |
| Release notes | PASS | CHANGELOG.md covers installation, controls and known limitations. The GitHub draft still needs review. |
| Branding cleared | BLOCKED | No clearance recorded for the John Wick title or film references. Review publisher identity and icon too. |

## Windows CI packaging check

18 December 2026 · [The original run](https://github.com/amitcando/John-Wick/actions/runs/50298831746/job/155147372429) passed tests and compilation. The graphical smoke process exited with code 101. Its panic message was unavailable.

All 32 automated tests passed locally, including the new packaged simulation test. Both staged and extracted executables passed the new headless packaging check locally. A separate copy without content/chapters/endings.ron exited with code 2 and identified the missing file. Both desktop smoke runs also completed 120 rendered frames. The headless check covers simulation and content loading. Continue to test the window and menus on a desktop before releasing.

## Installer verification

On 18 December 2026 the unsigned v1.0.0 installer ran silently into a temporary per-user folder. All 26 game files matched the packaged files. The Start menu shortcut targeted the installed executable, which completed the 120-frame smoke test in 2.164 seconds. Uninstall removed the executable, shortcut and uninstall registration. The interactive wizard, optional desktop shortcut and clean-machine behavior still need manual testing.

## Companion

Companion tests exercised following, sector reset, enemy fire, cover and a single rage trigger. The audio test measured two distinct synthesized cries. The rage screenshot uses a scripted loss. The old portrait texture is absent from the build and current source snapshot.

## Doors and navigation

Checked the home menu arrow and a scripted approach to an unlocked door. Both Windows smoke runs injected Enter near a cleared door in sector 7 and verified arrival in sector 8. Combat tests rejected a distant door, a blocked door and E at a cleared door. The ICO contains six sizes. The icon regression test checks the red background and dark artwork in all three window sizes. The logo is embedded in the EXE only.

## Auto-aim

Combat tests checked nearest enemy selection, dead enemies, cover, no clear target, precision override and firing during a strafe. Legacy settings loaded with auto-aim enabled. Both Windows smoke runs stepped past cover, moved and hit a visible guard with the simulated pointer aimed away. The manual sweep below ran with auto-aim disabled.

## Simultaneous input

The staged and extracted builds simulated D, a cursor sweep and held left click for 20 fixed ticks. The game checked movement and aim every tick and registered two shots. Tests also covered sprinting, crouching, precision aiming, quick taps during cooldown, pointer source fallback and keyboard-only play. These tests inject inputs after device polling. Physical mouse and touchpad behavior while holding WASD remains to be verified.

## Measurements and regressions

Intel Core Ultra 5 236V, Intel Arc 130V GPU (8GB). Launch JohnWick.exe --benchmark. A windowed 1920×1080 physical framebuffer rendered After Midnight with a stationary player. After 60 warmup frames, 600 measured frames averaged 59.81 FPS with a 99th percentile frame time of 19.23 ms. This short run does not prove a sustained 60 FPS in combat.

The first Extreme test player died against a boss. Adding dodge and grenade inputs to that test player allowed it to finish. The game balance did not change. The tests drive sector transitions separately from the window tests. A separate import test loaded a legacy record without a chapter field and verified that importing again preserves new progress.

Cargo Audit used the cached advisory database (--no-fetch) and reported 11 warnings. Macroquad 0.4.16 has RUSTSEC-2025-0035 and its fontdue dependency pulls unmaintained ttf-parser 0.25.1 (RUSTSEC-2026-0192). Nine heapless 0.8.0 warnings (RUSTSEC-2026-0574 through 0582) affect the lockfile. cargo tree --locked -i heapless returned no active Windows dependency. Review or replace affected integrations before release. No warning exemption was added.

## Remaining manual matrix

- [ ] Fresh user profile and first launch on clean Windows 10 and 11 x64 installations without developer tools.
- [ ] Disconnect the network. Play opening to ending on Story, Normal, Hard, Extreme and One Life. Time Normal with several players.
- [ ] Die before and after every checkpoint, retry and reload slots. Check One Life leaves unrelated saves intact.
- [ ] Exercise each key assignment, mouse aiming, controller disconnect, reconnect and return from pause.
- [ ] Test each audio channel, missing device, device hot swap and mute.
- [ ] Check Alt+Tab, resizing, F11, display timeout, 1366×768, 1080p, 1440p, ultrawide and Windows scaling.
- [ ] Restart the app, migrate an older installation, simulate disk-full and interrupted writes, verify a non-ASCII username and paths with spaces.
- [ ] Run extended combat, repeated replay and menu transitions. Measure memory, frame times and audio stability.
- [ ] Verify genuine hardware input, captions, accessibility, ranks and every unlock. Confirm the updated hosted Windows packaging job passes.
