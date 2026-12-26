# Security

Report vulnerabilities through [GitHub's private form](https://github.com/Yunnie-pin/GulaPilot/security/advisories/new), not in an issue. Describe how to reproduce the problem and what an attacker could do with it.

Only the latest release gets fixes.

## What GulaPilot protects

- Imported macros arrive turned off, and their risky steps must be read before they are saved.
- Macros written by an AI go through the same check, and are saved turned off. The text for the AI holds only what you wrote and the guide for writing macros, never your variables or other macros.
- When an AI changes a macro, addresses, file locations, commands, typed or copied texts, headers and values of variables are replaced by stand-ins before the macro leaves the app. Its name, app names, file patterns, new file names, variable names and notifications are not hidden. New or different risky steps must be read first, with the real values. The macro stays on or off as it was, and changes only when you save it.
- File names and variables cannot add another command to the Run a command action.
- The history and error messages of HTTP requests leave out the address, headers and body.
- The API key of your own AI is encrypted by Windows for your account, and never goes back to the window, into an export or into an error message. It is only sent to the address it was saved for, over HTTPS or to a server on your computer or home network, and never follows a redirect.
- GulaPilot runs without admin rights. It sends no data except through the macros you make, and to your own AI when you ask it to write or change one.

## What it does not protect

- **Macros you turn on yourself.** A macro can do anything your Windows account can do.
- **Passwords inside macros.** Addresses, headers and variables are stored as plain text in `%APPDATA%`. Addresses and headers in a macro are also part of its export.
- **Other programs in the same account.** They can read and change the macro files, and can ask Windows to decrypt the API key.
