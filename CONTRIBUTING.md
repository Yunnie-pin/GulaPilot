# Contributing

Bug reports, ideas and pull requests are welcome. For a large change, open an issue first, so that we agree on the direction before you spend time on it.

Report security problems [in private](SECURITY.md), not in an issue.

## Making a change

Set up the project as described in the [README](README.md#development), then check your work:

```powershell
npm test
npm run build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

- Add a test for behavior you add or fix.
- Texts of the interface are in `src/text.ts`, and the engine uses `say!`. Write them in both English and Indonesian.
- When something means the same as in GulaMacro, use the same type and field names, so that macros can still move between the two.
- Mark actions that could harm someone in `src/logic/review.ts`.
- Describe a new step in `src/logic/assistant-prompt.txt` as well, so that an AI can use it. Give a text field that may hold a password `isPrivate` in `src/logic/steps.ts`, so that no AI sees it.
- Avoid new dependencies unless they save a lot of code.

`cargo test` moves one temporary file to the Recycle Bin, then deletes it from there.

## Testing the installer

`scripts/check-installer.ps1` installs, upgrades and uninstalls GulaPilot. It refuses to run when GulaPilot is already installed or has data in that account.

By contributing, you agree that your work is released under the [GPLv3](LICENSE).
