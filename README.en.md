# Bandi (班底)

[繁體中文](README.md) | **English**

Bandi (班底) is an unofficial Traditional Chinese (Taiwan) edition of [ldjx7/multi-agent-account-manager](https://github.com/ldjx7/multi-agent-account-manager) (original name 叠号, Apache-2.0). It is not affiliated with or endorsed by the original author.

The original project is a workbench for AI assistants built on Tauri 2: several isolated accounts per AI service, group chats between AI assistants, and control of local and remote computers. For the full feature documentation see the [original project's README](https://github.com/ldjx7/multi-agent-account-manager#readme) (Simplified Chinese and English).

This edition publishes desktop builds only (Windows and macOS) and is based on upstream v0.9.12. Release tags are `v<upstream version>.<edition revision>`, for example `v0.9.12.1`.

![Main window](docs/zh-tw-fork/images/main.png)

![Google account sync](docs/zh-tw-fork/images/google-account-sync.png)

The accounts in the screenshots are demo data.

## Downloads and installation

The installers are on this repository's [Releases page](../../releases/latest).

| File | Description |
| --- | --- |
| `bandi-windows-x64-setup.exe` | Windows 64-bit (x64). Most PCs need this one. |
| `bandi-windows-x86-setup.exe` | Windows 32-bit (x86). Only needed on 32-bit Windows 10. |
| `bandi-macos-universal.dmg` | macOS 14 or later, Apple silicon and Intel. |

The same page has files a normal install does not need: `bandi-macos-universal.app.tar.gz` and `latest.json` (used by the in-app updater), `bandi-browser-extension.zip` (the optional browser extension, unchanged from the original project) and `SHA256SUMS.txt` (SHA-256 checksums).

### Windows

- The installer is not code-signed, so Windows shows a SmartScreen warning. Choose "More info", then "Run anyway".
- The installer follows the Windows display language: Traditional Chinese or English; other languages get Traditional Chinese.
- If the WebView2 runtime is missing, the installer downloads it from Microsoft, which needs an internet connection.
- The interface starts in Traditional Chinese when the Windows display language is Traditional Chinese and no language was chosen before. Otherwise pick it under Settings → General → Language.

### macOS

- The app is not signed or notarised by Apple, so the first launch is blocked. Open System Settings → Privacy & Security, scroll to the blocked-app notice and choose "Open Anyway".
- If macOS says the app is damaged, run this in Terminal and open it again:

  ```
  xattr -rd com.apple.quarantine /Applications/班底.app
  ```

## Differences from the original

1. Traditional Chinese (Taiwan) interface, including the tray menu and system notifications.
2. Renamed to 班底 in the interface, window title, tray, installer and Start menu.
3. A new default interface style, "Clean". The original look is still there as "Glass"; switch in Settings, on the appearance tab, under "Interface style".
4. The Windows installer has a Traditional Chinese version and follows the Windows display language.
5. The community-group and token-sponsorship entry points and their images are removed. The original project's sponsor ads, lottery and supporters list are not shown either.
6. Cloud sync has a "Google account" option: sign in once and the accounts and settings follow the Google account to other computers. See the [Google account sync guide](docs/zh-tw-fork/google-account-sync.md) (Traditional Chinese).
7. Update checks look at this repository's Releases only, so an update of the official app never replaces this edition.
8. A 32-bit Windows build is published as well.

[FORK-CHANGES.md](FORK-CHANGES.md) lists the files changed for each item.

## Relationship to the official app

- Bandi keeps the original program's data folder and, on Windows, its install folder, so existing accounts and settings stay.
- On Windows, installing Bandi replaces an official install that is in the default folder. Both use the same data; do not run them at the same time.
- To go back: uninstall Bandi without ticking the option that deletes application data, then install the official app.
- The official installers include two paid modules whose source is not public (a social-platform module and a fingerprint browser). Builds from this repository do not have them.
- With the interface language set to Simplified Chinese or English, the program still shows the original name 叠号.

## Data and privacy

- Accounts, sign-in states and settings are stored only on your own computer: `%APPDATA%\com.ldjx.accountmanager` on Windows, `~/Library/Application Support/com.ldjx.accountmanager` on macOS.
- The installers contain no accounts and no settings. A fresh install starts empty.
- This edition adds no usage tracking and sends nothing to its maintainer. It changes the original program's network behaviour in two ways only: update checks go to this repository's Releases (the app contacts GitHub at start-up), and community-group, sponsor and lottery information is not fetched. The anonymous usage statistics, log upload and "official account" added in upstream 0.9 need the original author's server address at build time; this repository's release workflow does not set it, so nothing is sent, although the options are still visible in Settings.
- Every other connection comes from a feature you use yourself, for example the AI services you add, Google account sync (the data goes into your own Google account), or a WebDAV or self-hosted sync server you configure. The relay for pairing across networks is off by default; its preset address is the original author's server and can be replaced by your own.
- Built-in Google sign-in exists only if the maintainer configured it for that build. Otherwise the sync screen shows two extra fields for your own OAuth client. The [guide](docs/zh-tw-fork/google-account-sync.md) covers both cases.

## Not yet verified

- The macOS build has not been tried on a real Mac.
- The 32-bit Windows build has not been tried on a real 32-bit Windows.
- The in-app update can only be exercised once there is a second release.
- Google account sync was tested against a simulated Google server only, not with a real Google account.

The [acceptance checklist](docs/zh-tw-fork/acceptance-checklist.md) (Traditional Chinese) lists what to check.

## Documentation

- [Google account sync guide](docs/zh-tw-fork/google-account-sync.md)
- [Acceptance checklist](docs/zh-tw-fork/acceptance-checklist.md)
- [Maintaining and releasing](docs/zh-tw-fork/README.md): releasing, following upstream, building locally, detailed install notes
- [FORK-CHANGES.md](FORK-CHANGES.md)

These documents are in Traditional Chinese, except FORK-CHANGES.md, which is bilingual.

## Building from source

You need Node.js 22, Rust (stable) and the platform's build tools: Visual Studio Build Tools with the C++ workload on Windows, Xcode Command Line Tools on macOS. The commands are in [Maintaining and releasing](docs/zh-tw-fork/README.md), in the section 「在自己電腦上建置」.

## Licence

Apache License 2.0; see [LICENSE](LICENSE). The original work belongs to the original project's authors. The changes of this edition are released under the same licence and are listed in [FORK-CHANGES.md](FORK-CHANGES.md) and the commit history.
