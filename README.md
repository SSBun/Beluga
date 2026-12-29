<div align="center">
  <img src="src/assets/app-icon.png" width="72" height="72" alt="Beluga whale">
  <h1>Beluga</h1>
  <p><strong>Type less. Remember less. Stay in your terminal.</strong><br>IDE-style autocomplete for Zsh on macOS.<br>Pick a Git branch, check a flag, or find last week’s build command.</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong>Download for macOS · v1.1.1</strong><br><a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip"><strong>Apple Silicon (M1+)</strong></a> · <a href="https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip"><strong>Intel</strong></a> · <a href="#first-completion">Quick start</a></p>
  <p><a href="README.md"><strong>English</strong></a> · <a href="docs/i18n/zh-CN/README.md">简体中文</a> · <a href="docs/i18n/zh-TW/README.md">繁體中文</a> · <a href="docs/i18n/ja/README.md">日本語</a> · <a href="docs/i18n/ko/README.md">한국어</a> · <a href="docs/i18n/de/README.md">Deutsch</a> · <a href="docs/i18n/fr/README.md">Français</a> · <a href="docs/i18n/es/README.md">Español</a> · <a href="docs/i18n/pt-BR/README.md">Português (Brasil)</a> · <a href="docs/i18n/ru/README.md">Русский</a></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4"><img src="docs/images/beluga-completion.webp" width="840" alt="Git commands, local branches, pnpm scripts and option help in Beluga"></a><br><sub>Git commands, local branches, pnpm scripts and option help in Beluga · <a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4">MP4</a></sub></p>
</div>

## What can I do with Beluga?

| To do this | Try this |
| --- | --- |
| Find an option | Type `git status --` and read the description of each option. |
| Switch branches | Type `git switch ` and choose a local branch in this repository. |
| Run a project script | Type `pnpm run ` to see scripts from the project's `package.json`. |
| Enter a nested directory | Type `cd ` and press Tab to complete one folder at a time. |
| Find a command from last week | Press `Ctrl+R` and filter by project, date, or exit status. |
| Repeat a workflow | After `git add`, Beluga can suggest `git commit` from your local history. You decide when to run it. |

## First completion

Beluga is a macOS menu bar app. It shows suggestions next to your cursor in local Zsh sessions in **Terminal.app, iTerm2, Ghostty, Kaku, and Rex**. Keep your prompt, colors, and terminal layout.

**Download for macOS** · [Apple Silicon (M1+)](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_aarch64.zip) · [Intel](https://github.com/SSBun/Beluga/releases/download/v1.1.1/Beluga_1.1.1_x86_64.zip) · [More releases](https://github.com/SSBun/Beluga/releases/latest)

> **Before you install** — Beluga uses ad-hoc signing and has no Apple notarization. You may need to allow the app in Privacy & Security on first launch. Terminal support backs up your existing `~/.zshenv` and adds a managed startup block. Your default shell stays the same.

1. Extract the ZIP, move `Beluga.app` to Applications, and open it.
2. In Terminal integration, find your terminal and select **Install support**.
3. Open macOS Accessibility settings from Permissions and grant access to this copy of Beluga. In General, turn on autocomplete.
4. Open a new Zsh tab. Type `git sta`, select `status`, and press Tab. You should see `git status` on the command line.

<details>
<summary>No suggestions? Want to remove terminal support?</summary>

Check that Beluga is running and the active tab uses Zsh in a supported terminal. After an update, check that the current app has Accessibility permission.

If you installed the CLI in Terminal integration, run `beluga doctor` in a new tab. Removing the last integration removes Beluga's managed block. If you edited the startup file, read the [recovery guide](docs/终端集成.md) first.

</details>

### Terminal support

New Zsh sessions default to experimental ZLE unless you saved a mode. Zsh starts external commands directly. If the panel is missing or a plugin conflicts, choose PTY in Terminal integration and open a new tab.

## Guides and shortcuts

<details>
<summary><strong>Look up usage as you type</strong></summary>

## Look up usage as you type

Select a command to see its usage next to the list. Toggle the documentation preview in General. Check an excerpt from a local `man` page or copy a [tldr-pages example](docs/内置命令示例.md) and adapt it. Coverage depends on the command and the manuals on your Mac.

The app includes [Fig completion specs](docs/内置补全规格.md) and examples for offline use from the first launch. Dynamic suggestions can call local tools that use the network.

### Suggestions for the current project

Type `git ` to see commands you use in this directory higher in the list. Try `git add ` for files in your working tree. When you change projects, the command palette uses nearby `package.json` and lock files to suggest npm, pnpm, or Yarn scripts.

Choose Classic or Modern in General and switch between ten interface languages. You can pause completion from the menu bar.

<p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4">Watch the npm autocomplete demo (11 seconds, 1080p)</a></p>

</details>

<details>
<summary><strong>Smart History and next-command prediction · Reusable snippets with editable fields</strong></summary>

## Pick up where you left off

### Smart History and next-command prediction

Remember a successful build from last week? Press `Ctrl+R`, then filter by current project, last seven days, and success. Press `Ctrl+F` to save a favorite or `Ctrl+T` to turn it into a snippet.

If you often run `git commit` after `git add`, Beluga can predict that step from your local history, project, and the previous exit status. You decide when to run the inserted command. Reset predictions at any time without clearing history.

### Command palette and shortcuts

| Default key | Action in local Zsh |
| --- | --- |
| `Ctrl+G` | Search history, favorites, predictions, scripts, snippets, and registered CLI tools. |
| `F2` | Cycle through sources in the palette. |
| `Enter` / `Esc` | Insert the selection or return to your draft with the cursor in its original position. |
| `Ctrl+R` | Search history. |
| `Ctrl+X`, then `n` | Accept a prediction. |

In Shortcuts, record, disable, or reset the bindings for the palette, history, and predictions. Changes apply to new sessions. Your custom Zsh bindings take precedence.

### Reusable snippets with editable fields

Create a snippet with the trigger `glog` and this template.

```text
git log --author="${1:Name}" --since="${2:1 week ago}" --oneline${0}
```

Type `glog` and accept the snippet. Edit the author, press Tab for the date range, or Shift+Tab to go back. `${0}` marks the final cursor position. Import and export snippets as JSON or limit a snippet to a project and its subdirectories.

</details>

<details>
<summary><strong>Remote completion (Experimental)</strong></summary>

## Remote completion

Install the `beluga` CLI in Terminal integration, open a new tab, and turn on suggestions in SSH completion. Connect to a trusted Linux host.

```sh
beluga ssh user@host
```

Type `docker lo` to find `logs`. To list all containers, try `docker container ls --al` and read what `--all` does.

| `docker lo` | `docker container ls --al` |
| :---: | :---: |
| ![Docker subcommands including logs](docs/images/docker.png) | ![The --all option and its description](docs/images/nested2.png) |

**Experimental** — Beluga uses built-in command and option definitions. Remote Zsh lists files and directories. Static suggestions do not confirm that a tool is installed. Use a single SSH hop with Unix socket forwarding. No remote service is required. Ordinary `ssh` stays unchanged. [Requirements and permissions](docs/终端集成.md#ssh-远程补全原型)

Use `Ctrl+N` / `Ctrl+P` to select, Tab to insert, and `Ctrl+G` to dismiss. Remote bindings can affect these keys. The SSH switch applies to new connections.

</details>

<details>
<summary><strong>Custom completions · Add your team&#x27;s CLI</strong></summary>

## Custom completions

### Define rules visually or in JSON

Suppose your team uses `mycli deploy --env` to select an environment. Save the following as JSON. In Extensions, import, review, and enable the rule. Type `mycli deploy --env pr` to see `production`.

```json
{
  "name": "mycli",
  "subcommands": [{
    "name": "deploy",
    "options": [{
      "name": "--env",
      "suggestions": ["development", "staging", "production"]
    }]
  }]
}
```

Imported rules start disabled. They cannot run arbitrary scripts and need separate permission to list directories. Explore the [community examples](extensions/README.md).

### Use existing tools

- **Read local help** — In Extensions, enter the absolute path to a trusted CLI. Read and Refresh run the program with `--help` as your user. Completion uses the saved results. Register only programs you trust.
- **Draft rules with AI** — Open help in Extensions and copy the prompt. Give your chosen assistant a sanitized help excerpt, then review its JSON before importing. Beluga does not upload the input for you.
- **Share with an SSH session** — Custom rules stay local by default. Enable a global rule and run `beluga ssh --extension mycli user@host` to share its static suggestions for one connection. Project rules and local directory permissions stay on your Mac.

<p align="center"><img src="docs/images/custom.png" width="360" alt="The production environment suggested for mycli over SSH"></p>

</details>

<details>
<summary><strong>Sync across Macs</strong></summary>

## Sync across Macs

Choose a folder managed by your cloud drive in Sync. Create the sync folder on one Mac and join it from the other. Encryption is the default format. Store the recovery key separately in a password manager. Your drive app transfers the files.

- Sync language, completion style, documentation preferences, and shortcuts. Global snippets and extensions are separate opt-ins.
- Sync now or check the folder every 30 seconds. Choose which version to keep if edits conflict.
- History, project scopes, and CLI trust stay local. Use plaintext JSON only in a trusted private folder. Readers can see the contents and writers can change them.

Sync is off by default. Cloud transfer between two physical Macs still needs end-to-end verification. Back up your settings first. [Sync guide](docs/多设备同步.md)

</details>

<details>
<summary><strong>Usage statistics</strong></summary>

## Usage statistics

Do you accept more paths or history suggestions? Compare sources over 7 days, 30 days, or all time. See accepted completions, characters saved, and active days. The time estimate assumes four characters per second.

<p align="center"><img src="docs/images/usage.png" width="580" alt="Daily completion counts and breakdown by source"><br><sub>Usage statistics with sample data.</sub></p>

</details>

<details>
<summary><strong>Privacy, permissions, and updates</strong></summary>

## Privacy, permissions, and updates

| Feature | What happens |
| --- | --- |
| Accessibility | Beluga identifies the active terminal and positions the panel near the cursor. Missing permission or uncertain focus can limit suggestions and insertion. |
| Smart History | When recording is on, commands and working directories stay on this Mac. Adjust retention, disable ranking, or clear history. Turning off recording keeps existing entries. |
| Private mode | Pauses recording, history suggestions, and statistics and hides history until you turn it off or restart Beluga. Zsh may still record commands. |
| Statistics | On by default. Local daily totals by source contain counts and character totals without command text or paths. Pause or clear them independently. |
| Network | Dynamic tools, SSH, update checks, and your cloud drive may use the network. Version 0.3.0 also downloads missing completion specs. |

Automatic updates are off by default. When enabled, Beluga checks, downloads, and verifies updates in the background. Installation waits until you quit normally. The new version starts the next time you open Beluga. Check manually from the menu bar or About. [Update guide](docs/自动更新.md)

</details>

<details>
<summary><strong>Check your connection</strong></summary>

## Check your connection

Compatible terminal helpers try to reconnect when Beluga restarts. See sessions, working directories, and running commands' status in Developer. Open a new tab to load a new helper or updated shell integration.

| Command | Purpose |
| --- | --- |
| `beluga status` | Check the local service. |
| `beluga doctor` | Check the helper, startup files, and Accessibility permission. |
| `beluga doctor --fix` | Back up recognized generated scripts and try to repair old application paths. |

</details>

## Contributing

Start with a completion rule for a CLI you know. Include example input, expected suggestions, and the tool version. For [bug reports](https://github.com/SSBun/Beluga/issues), include your macOS, terminal, and Beluga versions. Remove accounts, keys, private paths, and command history from screenshots and logs.

<details>
<summary><strong>Build from source</strong></summary>

### Build from source

Use macOS, Node.js 22, pnpm 9.11.0, Rust 1.91 or later, and Xcode Command Line Tools. The first dependency installation needs network access.

```sh
git clone https://github.com/SSBun/Beluga.git
cd Beluga
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm dev` starts the frontend only. Run `pnpm build:app` for a local debug bundle. Before submitting changes, run `pnpm check` to check translations and TypeScript.

Guides in Simplified Chinese · [Docs](docs/README.md) · [Terminal integration](docs/终端集成.md) · [Updates](docs/自动更新.md) · [Architecture and verification](docs/功能与验证.md)

</details>

## Acknowledgments and license

The completion engine comes from [Amazon Q Developer CLI v1.6.0](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f). Thanks to the [Fig](https://github.com/withfig/autocomplete), [Alacritty](https://github.com/alacritty/alacritty), [Tauri](https://github.com/tauri-apps/tauri), and [tldr-pages](https://github.com/tldr-pages/tldr) communities.

Project code is available under [MIT](LICENSE.MIT) or [Apache-2.0](LICENSE.APACHE). Third-party components and assets retain [their own terms](public/licenses/), including [CC BY 4.0](public/licenses/tldr.md) for tldr-pages examples. The code licenses grant no additional redistribution or trademark rights to the whale artwork.
