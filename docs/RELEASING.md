# Releasing GulaPilot

[`release.yml`](../.github/workflows/release.yml) prepares a release when a `vX.Y.Z` tag is pushed. The result is a **draft**, so nobody else sees it until you publish it.

## Steps

1. Change `version` in `src-tauri/Cargo.toml`. It is the only place that holds the version.
2. Run `cargo check` in `src-tauri` to update the lockfile, then commit and push to `main`.
3. Wait until CI is green, then push the tag:

   ```powershell
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

4. Open the draft on the Releases page, download the installer and try it on a real computer.
5. Tidy the release notes, then click **Publish release**.

A tag that differs from the version in `Cargo.toml` is rejected. The installer in the draft is the very file that CI has installed, upgraded and uninstalled.

## Check by hand

CI cannot test everything. Before publishing, try these:

- [ ] Install over the previous version. The macros and "Start with Windows" must stay as they were.
- [ ] Restart the computer. GulaPilot must be waiting in the tray.
- [ ] Run a macro that types, presses shortcuts and arranges windows.
- [ ] Import a file from GulaMacro, then import a GulaPilot export in GulaMacro.
- [ ] Lock the screen, put the computer to sleep, and plug in a USB drive.
- [ ] On a laptop: the battery and charger triggers.

## Signing

The installer is not signed, so Windows SmartScreen shows a warning until enough people have used it. Removing the warning takes a code signing certificate. [SignPath Foundation](https://signpath.org) offers them for free to open source projects that qualify.

Without one, users can still check where a file came from:

```powershell
gh attestation verify GulaPilot_X.Y.Z_x64-setup.exe --repo Yunnie-pin/GulaPilot
```
