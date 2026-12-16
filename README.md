<div align="center">
  <img src="src/assets/app-icon.png" width="112" height="112" alt="Beluga">
  <h1>Beluga</h1>
  <p><strong>Context-aware terminal completion for macOS.</strong></p>
  <p>See suggestions for commands, options, paths and history in a separate panel while using local zsh.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong><a href="https://github.com/SSBun/Beluga/releases/latest">Download</a></strong> · <a href="docs/终端集成.md">Terminal guide</a> · <a href="https://github.com/SSBun/Beluga/issues">Report an issue</a></p>
  <p><a href="README.md"><strong>English</strong></a> · <a href="docs/i18n/zh-CN/README.md">简体中文</a> · <a href="docs/i18n/zh-TW/README.md">繁體中文</a> · <a href="docs/i18n/ja/README.md">日本語</a> · <a href="docs/i18n/ko/README.md">한국어</a> · <a href="docs/i18n/de/README.md">Deutsch</a> · <a href="docs/i18n/fr/README.md">Français</a> · <a href="docs/i18n/es/README.md">Español</a> · <a href="docs/i18n/pt-BR/README.md">Português (Brasil)</a> · <a href="docs/i18n/ru/README.md">Русский</a></p>
  <p><small>The app and these READMEs support ten languages. Topic guides are currently in Simplified Chinese.</small></p>
</div>

<p align="center">
  <img src="docs/images/settings-general.png" width="1000" alt="Beluga 0.2.5 settings: language selection and completion controls">
</p>

*Actual 0.2.5 settings, captured on 2026-12-10. This image does not certify terminal insertion or an A → B upgrade.*

## Download and first use

[Download the latest release](https://github.com/SSBun/Beluga/releases/latest). Version **0.3.0**, macOS build **8**, provides ZIP installers for `aarch64` (Apple Silicon) and `x86_64` (Intel). Extract the ZIP and copy `Beluga.app` to Applications.

**Ad-hoc signed; not notarized by Apple.** No paid Apple developer certificate is required. On first launch, macOS may require you to allow the app in System Settings → Privacy & Security. Accessibility permission may need to be granted again after an update. Version 0.2.0 has no updater key or endpoint; install a newer version manually once.

1. Open Beluga and select **Install support** for your terminal in **Terminal integrations**.
2. In **Permissions**, open the macOS Accessibility settings and authorize the current app yourself. Use **Show in Finder** to locate it if an older entry remains.
3. Enable automatic completion in **General**. Open a new local zsh terminal tab or window and enter a command to observe suggestions. Existing shells do not reconnect automatically.

Installing support backs up and adds a Beluga-managed block at the top of `~/.zshenv`, and writes startup scripts in the app data directory. It does not change your default shell. Removing the last terminal integration removes only that block. See the [terminal guide](docs/终端集成.md) for recovery and manual-edit protection.

## What Beluga does

Beluga helps you find commands and enter them with less typing.

- **Find what to type next**. See suggestions for commands and options as you type.
- **Understand your choices**. Read short descriptions for commands and options in the suggestion panel.
- **Skip long paths**. Pick matching files and folders from the suggestion list instead of typing each name in full.
- **Keep using your terminal**. Use local zsh in Terminal.app, iTerm2, Ghostty or Rex.
- **Make it comfortable**. Choose Classic or Modern, use the app in one of ten languages, and turn completion on or off from the menu bar.

[Try Beluga](https://github.com/SSBun/Beluga/releases/latest) in your next terminal session.

## Updates and common commands

**Check for updates…** in the menu bar or About opens the Tauri updater. Notes are plain text. Downloads support progress, cancellation and retry; verified downloads install only after you select **Restart and update**. Automatic checks default to about 30 seconds after launch and every 24 hours, and can be disabled. Background errors or no-update results do not open a window. Network or manifest errors are reported instead of claiming that the app is current.

The fixed [update manifest](https://github.com/SSBun/Beluga/releases/latest/download/latest.json) and committed public key verify update archives and their signed version. This signature is separate from Apple notarization. Restarting interrupts completion; open a new terminal session afterward. See [updates and releases](docs/自动更新.md).

Install the `beluga` command from Terminal integrations, then open a new zsh session:

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status` checks the local service. `doctor` checks the helper, shell startup and Accessibility state. `doctor --fix` backs up recognized generated scripts before repairing old app paths; unresolved items require manual action. The command is installed at `~/.local/bin/beluga`, with that directory added to zsh `PATH`. Exit status is 0 for success and 1 for a problem. Output is English; `NO_COLOR` or redirection disables colors.

| Local data | Path |
| --- | --- |
| Settings | `~/Library/Application Support/Beluga/settings.json` |
| Runtime state | `~/Library/Application Support/Beluga/state.json` |
| App command history | `~/Library/Application Support/Beluga/history.sqlite` |
| Completion specifications | Built into Beluga and updated with the app |

The bundle ID is `com.ssbun.beluga`; the terminal helper is `beluga-term`.

## Scope and verification

Settings and session history stay on this Mac. [Fig specifications](public/licenses/fig-autocomplete.txt) load offline, even on first use. Dynamic suggestions can run local tools that access the network. Use only trusted custom specifications.

Beluga is under active development. Its native integration covers macOS, local zsh and the four terminals above. The minimum macOS version has not been independently verified. Rex support is local to the machine running Beluga. SSH, tmux, screen, other shells, Linux and Windows are outside this native path. AI chat, AWS account login, telemetry and the old InputMethodKit extension were not migrated into this app.

Missing Accessibility permission, unclear terminal focus, an executing command or an unavailable position can restrict suggestions and insertion. Installation or connection status alone does not prove that candidate positioning, selection and insertion work in every terminal.

[0.2.5 CI](https://github.com/SSBun/Beluga/actions/runs/48502918542) and [release automation](https://github.com/SSBun/Beluga/actions/runs/48502926904) passed on both architectures on their first runs. Public archives, checksums, updater signatures, bundle versions and architectures were checked. The 0.2.5 settings window was also opened for the screenshot. Full candidate interaction, A → B installation/restart, settings retention and Accessibility continuity remain unverified. These documentation changes run no unit or project test suite. See [feature evidence](docs/功能与验证.md), [terminal verification](docs/终端集成.md) and [release boundaries](docs/自动更新.md).

## Build and contribute

Building requires macOS, Node.js 22, pnpm `9.11.0`, Rust `1.91` or newer, Xcode Command Line Tools and network access. Normal builds use committed icon assets; regenerating them additionally requires Xcode `actool` and the [brand workflow](assets/branding/README.md).

From the repository root:

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build` builds workspace dependencies and the frontend. Build `beluga-term` before native development. `pnpm dev` alone starts only the frontend. To package a local debug app:

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

The helper is bundled in `Contents/Resources/bin/`. Local builds default to ad-hoc signing; an existing personal certificate can be selected with `BELUGA_SIGNING_IDENTITY`. This does not notarize or publish the app. `pnpm check` checks TypeScript; `pnpm build` does not replace a native build or interaction checks. Source pushes run CI; new version tags publish releases after version and CHANGELOG checks.

Report reproducible issues through [GitHub Issues](https://github.com/SSBun/Beluga/issues), with app/macOS/terminal versions, signing and permission state, steps, expected and actual behavior. Remove private paths, accounts, keys and command history. Preserve upstream copyright notices when contributing.

## Documentation and licensing

- [Documentation index](docs/README.md): setup, troubleshooting and development.
- [Terminal integrations](docs/终端集成.md): configuration, recovery and verification.
- [Features and architecture](docs/功能与验证.md): implementation scope and evidence.
- [Updates](docs/自动更新.md), [CHANGELOG](CHANGELOG.md), [brand sources](assets/branding/README.md).

The engine comes from [Amazon Q Developer CLI v1.6.0, commit 6d13844](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). The project retains [MIT](LICENSE.MIT), [Apache-2.0](LICENSE.APACHE) and original notices; components follow their respective terms. `alacritty_terminal` retains Apache-2.0. Beluga does not use AWS branding. The user-provided whale artwork has no separate redistribution or trademark grant; code licenses do not grant additional brand rights. The [social cover](assets/branding/social-preview.png) has an [editable SVG](assets/branding/social-preview.svg).
