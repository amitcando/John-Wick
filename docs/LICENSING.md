# Licensing and attribution

## Original code

The [MIT license](../LICENSE) covers the original software in src, tests, build.rs and scripts, including the implementation of rendering and audio. Keep the copyright and permission notice with copies or substantial portions of that software.

## Separate materials

The code license does not grant rights to the game title, film references, logos, artwork, screenshots, story, characters, dialogue or sound assets. This distinction also applies to creative material embedded in source files. Third-party packages and fonts retain their own terms.

The John Wick title, chapter names and supplied Windows icon have no recorded distribution clearance. Review or replace those materials before publishing a repository or binary containing them. Check the inventory below when preparing a fork.

## Asset inventory

| Material | Creation and modifications | Author record | Status |
|---|---|---|---|
| assets/characters/vale.txt and field.txt | Pixel rows drawn for this project, recolored and posed in src/art.rs | Project-generated for amitcando with Codex | Owner review pending |
| assets/icons/contract.ico | Windows launcher and taskbar icon converted from logo.jpg by scripts/icon.ps1 | User-supplied artwork | Distribution rights unverified |
| City, coupe, hound, props, lighting and UI | Original procedural drawing routines in src/art.rs and src/art/rooftop.rs | Same project | Owner review pending |
| One-shot musical cues and effects | Synthesized vocal pair, pitch sweeps, filtered transients, tuned resonances and reflections in src/audio.rs, generated locally | Same project | No sampled recordings. Owner review pending |
| Chapter, dialogue and settings | Written in RON and Rust for this project | Same project | Owner review pending |
| Screenshots | Unedited window captures using --capture | Same project | Include engine font |
| ProggyClean.ttf | Embedded unchanged by Macroquad 0.4.16 | Third-party font, provenance review pending | Obtain and verify notices before release |

## Third-party review

[The dependency inventory](DEPENDENCIES.md) lists Cargo metadata declarations for the Windows target and build tools. Bevy App and ECS supply scheduling, Macroquad supplies rendering and audio, gilrs supplies gamepad input, Serde and RON encode data, tracing handles diagnostics and winresource embeds Windows metadata.

The packaged NOTICES.txt collects root-level license, copying, notice and copyright files from the locked Windows crate graph. Six crates lack a matching root file in this build (dasp_frame, dasp_sample, gilrs, gilrs-core, quad-rand and quad-snd). The collection includes build dependencies and is incomplete for distribution. Reconcile the shipped binary with the lockfile, collect required upstream license texts and notices, review the embedded ProggyClean font separately and audit any native libraries. No third-party rights are granted by this repository. Public release is blocked.
