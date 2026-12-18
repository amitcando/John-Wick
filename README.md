# John Wick

**v1.0.0 · Windows x64 · Offline single player · [MIT-licensed code](LICENSE)**

[About](#about-the-game) · [Screenshots](#screenshots) · [Quick start](#quick-start) · [Campaign](#campaign) · [Performance](#performance) · [Contributing](#contributing)

![Home menu with Elias, his dog and a parked coupe overlooking the city in the rain](screenshots/menu.png)

## About the game

Retired operative Elias Vale finds his own death certificate. Then he discovers a list of two hundred neighbors whose records are about to disappear. Following Mira’s radio signal, he sets out to recover the evidence before someone can erase an entire neighborhood on paper.

This top-down pixel-art shooter by **amitcando** combines short firefights with stealth missions. Move between cover with your dog, watch where guards are aiming, and find a route to the exit. In stealth sectors you can slip away once the guards lose track of you.

- **Six chapters** contain 30 missions, 90 sectors and six boss encounters. Start at any chapter and choose from five difficulties.
- **Auto-aim** tracks the nearest enemy with a clear line of fire. You control when to shoot and can override the lock to aim manually.
- **Your dog** follows your path through cover. Two health marks show how much danger the dog is in. If the dog dies, Elias cries out twice and deals 50% more damage for six seconds. The dog returns on retry or in the next sector.
- **Sound** comes from weapon effects, footsteps and short musical cues. Rain is visual only. Adjust each sound category in Settings.

The game follows an original story with Elias and Mira. It has no affiliation with the film series.

## Screenshots

Select any screenshot to open the full-size capture. These images come from the Windows game’s capture mode.

| **Chapter selection** | **About** |
| --- | --- |
| [![Six chapter entries alongside a completed chapter counter](screenshots/chapters.png)](screenshots/chapters.png) | [![About page describing Elias Vale and the falsified records](screenshots/about.png)](screenshots/about.png) |
| Choose a starting chapter and check your progress. | Read the premise and credits from the question mark menu. |

| **The Visitor** | **Target lock** |
| --- | --- |
| [![Elias and his dog face the first guard across a divided room](screenshots/opening.png)](screenshots/opening.png) | [![Gold reticle centered on the guard after Elias steps past cover](screenshots/auto-aim.png)](screenshots/auto-aim.png) |
| Start with a pistol and use the walls to break sight lines. | Step out from cover to acquire a clear target. |

| **Gun safe** | **After Midnight** |
| --- | --- |
| [![Two guards between Elias and the resupply objective](screenshots/safe.png)](screenshots/safe.png) | [![Purple-lit club floor with guards and narrow lanes between crates](screenshots/game.png)](screenshots/game.png) |
| Reach the gun safe to replenish ammunition. | Use the gaps between patrols to reach the security door. |

| **Companion loss** | **Sector exit** |
| --- | --- |
| [![Rage timer and damage bonus below the arena after a scripted companion loss](screenshots/rage.png)](screenshots/rage.png) | [![Green EXIT sign above the door with the Enter prompt visible](screenshots/door.png)](screenshots/door.png) |
| The red countdown shows how long the damage bonus lasts. | Approach the unlocked door and press Enter to advance. |

| **How to play** | **Settings** |
| --- | --- |
| [![In-game help page showing movement, combat and exit controls](screenshots/help.png)](screenshots/help.png) | [![Two columns of volume, display, accessibility and aiming options](screenshots/settings.png)](screenshots/settings.png) |
| Press F1 from the home or pause menu for a quick reminder. | Adjust auto-aim, captions, screen shake and key bindings. |

## Quick start

For a Windows x64 installation, run **JohnWick-v1.0.0-Setup.exe**. Setup installs for the current user and offers a desktop shortcut. Open **John Wick** from Start. Remove it through Windows Settings → Apps. Saves stay in your profile.

For portable play, extract **JohnWick-v1.0.0-Windows-x64.zip** and keep `assets` and `content` beside `JohnWick.exe`. The source ZIP is for developers.

1. Open the game. Choose **New Game** or **Chapters**, pick a difficulty and press **Enter** to advance dialogue.
2. Clear the threats or escape detection where stealth is allowed. When the **EXIT** sign turns green, walk to the door and press **Enter**.

| Action | Keyboard and mouse | Controller |
|---|---|---|
| Move | WASD | Left stick |
| Fire while moving | Hold left click or J | Right trigger |
| Aim manually | Right-click for precision or use the arrow keys | Left trigger or right stick |
| Roll / reload | Space / R | East / West |
| Switch weapon / inventory | Q / Tab | North / Select |
| Use the exit / salvage ammo | Enter / E | South |
| Pause | Esc | Start |

For free mouse aiming, choose **Settings → Auto-aim → OFF → Apply**. Click **?** on the home or pause screen to open **How to Play** and **About**. See [all controls](docs/CONTROLS.md) and [troubleshooting](docs/TROUBLESHOOTING.md).

## Campaign

| Chapter | Story |
|---|---|
| John Wick | Find the ledger and identify the person who signed the order. |
| John Wick: Chapter 2 | Trace a forged certificate to a print shop and call for survivors. |
| John Wick: Chapter 3 - Parabellum | Restore the pumps and evacuate a shelter before the flood. |
| John Wick: Chapter 4 | Rescue a missing radio operator and expose a forged recording. |
| From the World of John Wick: Ballerina | Follow a printer's hidden instructions with his daughter Ines. |
| Final Debt | Recover the deeds and bring the evidence to the public square. |

### Saves and difficulty

**Continue** opens the save picker. Story, Normal and Hard allow three manual slots that restore the start of a sector. Extreme saves at mission boundaries. One Life restarts the selected chapter on death. Choose **Next Chapter** after an ending to keep your difficulty.

Back up `%LOCALAPPDATA%\amitcando\JohnWick` before moving computers. Compatible older saves are imported into empty slots only.

## Performance

The v1.0.0 Windows release build averaged **59.81 FPS** in the built-in benchmark. The player stood still in *After Midnight* during this short run.

| Measurement | Result |
|---|---|
| CPU and graphics | Intel Core Ultra 5 236V · Intel Arc 130V |
| Display | 1920 × 1080 physical pixels, windowed |
| Sample | 60 warm-up frames followed by 600 measured frames |
| 99th-percentile frame time | 19.23 ms |

This run measures one scene on one PC. Sustained combat performance, minimum hardware requirements and clean installations on Windows 10 and 11 remain unverified. See the [test report](docs/TESTING.md) for the 31 automated tests, packaged launch checks and remaining manual checks.

To repeat the benchmark, open PowerShell in the extracted game folder. The game exits after the run. The command below prints the timing line from that run’s log.

```powershell
$run = Start-Process -FilePath .\JohnWick.exe -ArgumentList '--benchmark' -PassThru -Wait
Get-Content "$env:TEMP\JW-$($run.Id)\logs\latest.log" | Select-String 'mean FPS'
```

## Build from source

From the project root on Windows, use PowerShell 7 with Rustup, Visual Studio C++ build tools and the Windows SDK.

```powershell
./scripts/setup.ps1
./scripts/test.ps1
./scripts/build.ps1
./target/release/JohnWick.exe
```

## Contributing

Bug reports, playtest feedback, documentation fixes and regression tests are welcome. For a gameplay issue, include the chapter, sector, difficulty, input device and steps that reproduce it. For a slowdown, include the scene, display resolution, hardware and benchmark result.

Read the [contribution guide](CONTRIBUTING.md) for setup, code locations, screenshots and pull request checks. The game uses Rust, Bevy App/ECS and Macroquad. See [building on Windows](docs/BUILDING.md), [architecture](docs/ARCHITECTURE.md) and [campaign authoring](docs/CHAPTER_DEVELOPMENT.md).

## License and release status

The original source code is available under the [MIT license](LICENSE). Artwork, story, screenshots, branding and third-party materials have [separate terms](docs/LICENSING.md).

The unsigned Windows build is for private testing. Public distribution is pending review of branding, artwork, third-party notices, dependency warnings and clean-machine testing.

[Release notes](CHANGELOG.md) · [Release checklist](docs/RELEASE.md) · [Asset records](docs/LICENSING.md#asset-inventory) · [Dependency inventory](docs/DEPENDENCIES.md)
