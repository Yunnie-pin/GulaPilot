<h1 align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/banner-light.svg">
    <img src="docs/banner-dark.svg" width="100%" alt="GulaPilot: when something happens on your PC, your macro takes it from there">
  </picture>
</h1>

<p align="center">
  <a href="https://github.com/Yunnie-pin/GulaPilot/actions/workflows/ci.yml"><img src="https://github.com/Yunnie-pin/GulaPilot/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPLv3-ffcc00.svg?labelColor=17191b" alt="License: GPLv3"></a>
</p>

<p align="center">
  <a href="#what-a-macro-looks-like">Examples</a> ·
  <a href="#describe-it-to-an-ai">AI</a> ·
  <a href="#a-look-inside">Screenshots</a> ·
  <a href="#install">Install</a> ·
  <a href="#works-with-gulamacro">GulaMacro</a> ·
  <a href="#macro-format">Format</a> ·
  <a href="#development">Development</a>
</p>

GulaPilot automates small jobs on Windows: when something happens and your conditions are met, it does what you chose. It waits in the tray, needs no account and no admin rights, and its installer is under 2 MB. It is the desktop sibling of [GulaMacro](https://github.com/Yunnie-pin/GulaMacro) for Android.

## What a macro looks like

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/macros-light.svg">
  <img src="docs/macros-dark.svg" width="100%" alt="Tidy downloads: a new PDF in Downloads moves to Documents. Work mode: Ctrl + Alt + K on weekdays opens VS Code and GitHub side by side. Save battery: below 20%, show a notification.">
</picture>

These three come with GulaPilot. Pick one, change what you like and save it, start from scratch, or [describe what you want](#describe-it-to-an-ai).

Any of these can be combined:

| When | Only if | Do |
|---|---|---|
| A shortcut is pressed | It is a certain day or time | Open, close and arrange apps |
| A file lands in a folder | An app is in use | Move, copy, rename or recycle files |
| An app opens or closes | The battery is low or high | Type text, press keys, set the clipboard |
| Windows starts, or the clock reaches a time | The charger is plugged in or not | Change the volume, lock or sleep |
| The battery, charger or a USB drive changes | A variable has a certain value | Notify, send HTTP requests, run commands |

## Describe it to an AI

1. Choose **Ask an AI** and write what your computer should do.
2. Choose ChatGPT, Claude or Gemini. GulaPilot copies your request and opens the site, where you paste it. Any other chat app works too.
3. Paste the answer back into GulaPilot.

Risky steps are shown in red and must be read first. The macro then opens in the editor, with the guesses of the AI marked **Check this**, and stays off until you turn it on.

No API key is needed this way. GulaPilot itself sends nothing: only your request and the guide for writing macros are copied, never your variables or other macros.

### Change a macro

Open a macro and choose **Change with AI**. New and different steps are marked **Check this**, new risky ones must be read first, and nothing changes until you save. One **Undo** takes it all back.

The AI sees the macro with its name, app names, file patterns and notifications. Addresses, file locations, commands, typed or copied texts, headers and values of variables are replaced by stand-ins such as `PRIVATE1`, and put back on your computer.

### Connect your own AI

To skip the copying, choose **Your own AI** in Settings and enter an API key for Claude, ChatGPT, Gemini, DeepSeek or OpenRouter. A server that uses the OpenAI format works too, such as Ollama at `http://localhost:11434/v1`. **Write macro** then asks it directly.

- Your request and the guide for writing macros go to that service, and the macro when you ask to change it, with private values hidden. Values of variables and other macros never do.
- When the answer cannot be used, GulaPilot asks for one correction. The service may charge for each request, also for one you cancel.
- Windows encrypts the key for your account. It is not part of an export.

## A look inside

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/list-light.webp">
  <img src="docs/list-dark.webp" width="100%" alt="The list of macros, each drawn as a route from its trigger to its actions, with a switch and a run button">
</picture>

<table>
<tr>
<td width="50%"><picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/editor-light.webp">
  <img src="docs/editor-dark.webp" width="100%" alt="The editor with the steps of Work mode on the left and the settings of the selected step on the right">
</picture></td>
<td width="50%"><picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/import-light.webp">
  <img src="docs/import-dark.webp" width="100%" alt="An imported macro under review, with a command shown in red and a box to tick before saving">
</picture></td>
</tr>
<tr>
<td align="center"><sub><b>Build</b> a macro step by step, and try it before you save</sub></td>
<td align="center"><sub><b>Check</b> macros from others, with risky steps in red</sub></td>
</tr>
</table>

- **History** keeps the last 500 entries, with the reason when a macro failed or was skipped.
- **Variables** are small notes that all macros share.
- **Settings** cover starting with Windows, pausing in full screen, backups and dark mode. GulaPilot speaks English, and Indonesian if you choose it there.

`Ctrl + Alt + Esc` stops the running macros from any app.

## Install

1. Download `GulaPilot_…_x64-setup.exe` from the [releases](https://github.com/Yunnie-pin/GulaPilot/releases).
2. Open it. The installer is not signed, so Windows may show a warning: choose **More info**, then **Run anyway**.
3. To update, install the new version over the old one. Your macros and settings stay.

Requires 64-bit Windows 10 or 11. Uninstalling keeps your macros, unless you tick the box to delete them.

## Works with GulaMacro

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/exchange-light.svg">
  <img src="docs/exchange-dark.svg" width="100%" alt="Macros move between GulaMacro on Android and GulaPilot on Windows as a JSON file, and arrive turned off">
</picture>

Both apps read the same exported file. Steps that the device does not have are kept, but cannot run there.

## Built to be careful

- **Files are never overwritten.** A file whose name is taken gets a number: `report (2).pdf`.
- **Downloads are moved only once they are complete.**
- **No guessing.** A condition that cannot be checked counts as not met.
- **Commands stay as you wrote them.** A file name or variable that contains characters such as `&` or `"` is refused inside a command, so it cannot add another one.
- **HTTP requests are repeated only when the server certainly has not handled them**, and the history leaves out their address.
- **Runaway macros are held back** after 100 runs in a minute.
- **Only the shortcuts you set are listened to.**

[SECURITY.md](SECURITY.md) lists what GulaPilot does and does not protect against.

## Macro format

Macros are stored in `%APPDATA%\io.github.yunniepin.gulapilot\macros.json`, in the same structure as GulaMacro. The file is read when GulaPilot starts, so quit the app before you edit it. A damaged file is kept as `macros.json.corrupt`.

Exported files look like `{"format": 1, "macros": [...]}`.

<details>
<summary><b>Types shared with GulaMacro</b></summary>

| Part | Types |
|---|---|
| Triggers | `time`, `boot`, `battery_level`, `charging` |
| Conditions | `day_of_week`, `time_range`, `battery_level`, `charging_state`, `variable` |
| Actions | `notify`, `delay`, `set_variable`, `increment_variable`, `http_request`, `if` |

</details>

<details>
<summary><b>Types only on the computer</b></summary>

| Part | Type | Fields |
|---|---|---|
| Triggers | `hotkey` | `keys` |
| | `file_added` | `folder`, `pattern` |
| | `program` | `program`, `state` (`opened`, `closed`) |
| | `drive` | `state` (`connected`, `disconnected`) |
| Conditions | `program_active` | `program` |
| Actions | `open` | `target` |
| | `close_program` | `program` |
| | `arrange_windows` | `left`, `right`, `percent`, `layout` (`columns`, `rows`, `full`) |
| | `move_file`, `copy_file` | `file`, `to` |
| | `rename_file` | `file`, `name` |
| | `trash_file` | `file` |
| | `type_text`, `set_clipboard` | `text` |
| | `press_keys` | `keys` |
| | `set_volume` | `percent` |
| | `lock_screen`, `sleep` | |
| | `run_command` | `command` |

</details>

Names in braces are replaced with their value: `{downloads}`, `{documents}`, `{browser}`, `{trigger.path}`, `{trigger.name}`, `{trigger.percent}` and your variables. Write `{url:name}` in an address and `{json:name}` inside JSON.

## Development

Requires [Rust](https://rustup.rs), Node.js 24, and the Visual Studio C++ Build Tools with the Windows 11 SDK.

```powershell
npm install
npm run tauri dev
```

| Command | Where | Description |
|---|---|---|
| `npm run tauri build` | root | Build the app into `src-tauri/target/release`, and its installer into `bundle/nsis` there |
| `npm test` | root | Test the interface |
| `cargo test` | `src-tauri` | Test the engine |
| `cargo clippy --all-targets -- -D warnings` | `src-tauri` | Check the code |

Read [CONTRIBUTING.md](CONTRIBUTING.md) before you send a change, and [docs/RELEASING.md](docs/RELEASING.md) to make a release.

## License

[GPLv3](LICENSE)
