# Prepare GitHub and Windows builds

## GitHub source snapshot

Run ./scripts/source.ps1 from a clean committed checkout to create the source ZIP and checksum in dist. The source ZIP contains only the tracked files at one commit. Extract it first. Keep the hidden .github directory and the root Cargo.toml together. The archive omits Git history, local build output and player data. Use the extracted folder as the root of a new repository. The original code uses the [MIT license](../LICENSE). Review [separate materials](LICENSING.md) before sharing the full tree publicly. Check the commit author address before pushing. Avoid pushing the original development history if old assets or author details should stay private.

The source ZIP is for building. Players can use the Setup EXE or the portable Windows ZIP. Keep dist and target out of Git.

For a new repository, open a terminal inside the extracted source folder and run the following commands. Review the staged files and commit identity before committing. Use an empty remote so there is only one README and one license.

```powershell
git init -b main
git add .
git status --short
git var GIT_AUTHOR_IDENT
git commit -m "Initial source release v1.0.0"
```

After reviewing the materials for your intended visibility, add the remote URL supplied by GitHub and push the main branch. Do not upload the ZIP itself as a source file.

## Verify a Windows build

1. Follow BUILDING.md from a clean checkout. Run the full test, build, packaging and installer scripts with the pinned toolchain.
2. Check the version in Cargo.toml, Windows file properties, CHANGELOG.md and the menu. Compare the Windows ZIP with its own SHA-256 sidecar. Each build has its own checksum.
3. Check TESTING.md and LICENSING.md. Review the Windows dependency notices, audit reports and contributor records. Test the extracted build on clean Windows 10 and 11 machines. The optional SigningThumbprint parameter on package.ps1 requires a real certificate and signtool.
4. Keep RIGHTS_APPROVED unset until review is complete. CI runs on pushes to main and pull requests. CI uploads Windows artifacts only for a reviewed commit. Review the separate dependency workflow and resolve outstanding findings.

## Draft after clearance

After authorization, set the repository variable RIGHTS_APPROVED to the exact full Git commit SHA reviewed on GitHub. Tag that same commit v1.0.0 and push the tag. The draft workflow checks the tag against Cargo.toml and verifies the approved commit, builds the portable ZIP and installer, creates a draft with the changelog, downloads all four artifacts and verifies the files. Its manual trigger takes the same existing tag. Inspect the draft before any public action. Do not use the variable to bypass unresolved review items.

Suggested description — Offline top-down action game for Windows built with Rust, Bevy ECS and Macroquad.
