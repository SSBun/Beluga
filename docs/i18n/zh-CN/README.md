<div align="center">
  <img src="../../../src/assets/app-icon.png" width="112" height="112" alt="Beluga">
  <h1>Beluga</h1>
  <p><strong>面向 macOS 的终端上下文补全。</strong></p>
  <p>使用本地 zsh 时，在独立候选面板中查看命令、参数、路径和历史建议。</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong><a href="https://github.com/SSBun/Beluga/releases/latest">下载安装</a></strong> · <a href="../../终端集成.md">终端指南</a> · <a href="https://github.com/SSBun/Beluga/issues">反馈问题</a></p>
  <p><a href="../../../README.md">English</a> · <a href="README.md"><strong>简体中文</strong></a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><small>应用界面和 README 支持十种语言；专题文档目前为简体中文。</small></p>
</div>

<p align="center">
  <img src="../../images/settings-general.png" width="1000" alt="Beluga 0.2.5 设置页：语言选择与补全开关">
</p>

*0.2.5 实际设置页，采集于 2026-12-10。此图不代表终端写回或 A → B 升级已验收。*

## 下载与首次使用

前往[最新 Release](https://github.com/SSBun/Beluga/releases/latest)。**0.3.0**（macOS 构建号 **8**）提供 `aarch64`（Apple Silicon）和 `x86_64`（Intel）ZIP 安装包。解压后将 `Beluga.app` 复制到 Applications。

**使用 ad-hoc 签名，未经 Apple 公证**，不需要付费 Apple 开发者证书。首次打开时，可能需要在「系统设置 → 隐私与安全」中手动允许；升级后辅助功能权限可能需要重新授权。0.2.0 未配置更新公钥和 endpoint，需要手动安装一次新版。

1. 打开 Beluga，在「终端集成」页为所用终端选择「安装支持」。
2. 在「权限」页打开 macOS 辅助功能设置，由本人授权当前应用。若留有旧条目，用「在 Finder 中显示」定位当前 App。
3. 在「通用」页开启自动补全，新开本地 zsh 终端窗口或标签页，输入命令观察候选。既有 Shell 不会自动重新接入。

安装支持会备份并在 `~/.zshenv` 顶部加入 Beluga 管理区块，在应用数据目录写入启动脚本；不更改默认 Shell。移除最后一个终端支持时仅移除该区块。恢复与手动编辑保护见[终端指南](../../../docs/终端集成.md)。

## 核心能力

少记命令，少打路径，让终端操作更顺手。

- **边输入，边找命令**：输入时就能看到命令和选项建议。
- **看懂再选**：在候选面板中查看命令和选项的简短说明。
- **长路径，不必打全**：从候选列表中选择匹配的文件和文件夹，省下逐字输入的操作。
- **继续用熟悉的终端**：支持 Terminal.app、iTerm2、Ghostty 和 Rex 的本地 zsh 会话。
- **按习惯调整**：选择 Classic 或 Modern 样式，使用十种界面语言之一，随时从菜单栏开关补全。

[下载 Beluga](https://github.com/SSBun/Beluga/releases/latest)，在下一个终端会话中试试。

## 更新与常用命令

菜单栏或「关于」页的「检查更新…」打开 Tauri 更新窗口。说明以纯文本显示，下载支持进度、取消和重试；验签通过后仍须由用户选择「重启并更新」。自动检查默认在启动约 30 秒后及每 24 小时执行，可关闭；无更新或后台失败不弹窗。网络或清单错误会明确报告，不假报已是最新版。

固定[更新清单](https://github.com/SSBun/Beluga/releases/latest/download/latest.json)和已提交公钥验证归档及其签名版本，该签名与 Apple 公证不同。重启会中断补全，之后需要新开终端会话。见[更新与发行说明](../../../docs/自动更新.md)。

在「终端集成」页安装 `beluga` 命令，再新开 zsh 会话：

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status` 检查本机服务，`doctor` 检查 helper、Shell 启动入口与辅助功能状态。`doctor --fix` 先备份确认属于应用生成的脚本，再修复旧 App 路径；无法修复的项需手动处理。命令位于 `~/.local/bin/beluga`，目录会加入 zsh `PATH`。成功返回 0，有问题返回 1。输出为英文，重定向或设置 `NO_COLOR` 时不显示颜色。

| 本地数据 | 路径 |
| --- | --- |
| 设置 | `~/Library/Application Support/Beluga/settings.json` |
| 运行状态 | `~/Library/Application Support/Beluga/state.json` |
| 应用命令历史 | `~/Library/Application Support/Beluga/history.sqlite` |
| 补全规格 | 内置于 Beluga，随应用版本更新 |

Bundle ID 为 `com.ssbun.beluga`，终端组件为 `beluga-term`。

## 支持范围与验证

设置及应用会话历史保存在本机。[Fig 补全规格](../../../public/licenses/fig-autocomplete.txt) 首次使用即可离线加载。动态候选可能调用需要联网的本机工具。请只使用可信的自定义规格。

项目仍在开发，原生接入面向 macOS、本地 zsh 和上述四种终端；最低 macOS 版本尚未独立验证。Rex 仅覆盖运行 Beluga 的本机会话。SSH、tmux、screen、其他 Shell、Linux 和 Windows 不在该原生入口支持范围。AI 聊天、AWS 账号登录、遥测和旧 InputMethodKit 扩展未迁入当前应用。

辅助功能权限缺失、焦点不明确、命令执行中或位置不可用时，会限制候选显示和写回。「已安装」或「已连接」不等于所有终端的定位、选择与插入均已验收。

[0.2.5 CI](https://github.com/SSBun/Beluga/actions/runs/48502918542) 和[发行流水线](https://github.com/SSBun/Beluga/actions/runs/48502926904) 的双架构首次运行成功，公开归档、摘要、更新签名、包内版本和架构已核对；本轮也实际打开 0.2.5 设置页采集截图。完整候选交互、A → B 安装重启、设置保留及辅助功能权限连续性仍未验证。本次文档变更不运行单元测试或项目测试套件。参见[功能证据](../../../docs/功能与验证.md)、[终端验证](../../../docs/终端集成.md)与[发行边界](../../../docs/自动更新.md)。

## 构建与贡献

构建需要 macOS、Node.js 22、pnpm `9.11.0`、Rust `1.91` 或更新版本、Xcode Command Line Tools 与网络。常规构建复用已提交图标；重新生成图标另需 Xcode `actool`，见[品牌流程](../../../assets/branding/README.md)。

在仓库根目录执行：

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build` 构建工作区依赖和前端；原生开发前先构建 `beluga-term`。单独 `pnpm dev` 仅启动前端。本地 debug 打包：

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

helper 随包放在 `Contents/Resources/bin/`。本地默认 ad-hoc 签名，可用 `BELUGA_SIGNING_IDENTITY` 选择已有个人证书，但不会因此完成公证或发布。`pnpm check` 检查 TypeScript，`pnpm build` 不能代替原生构建或交互验证。源码推送运行 CI，新版本标签在版本与 CHANGELOG 核对后触发自动发行。

请通过 [GitHub Issues](https://github.com/SSBun/Beluga/issues) 提供应用、macOS、终端版本，签名与权限状态，复现步骤及预期与实际结果。先移除私人路径、账号、密钥和命令历史。贡献时保留上游版权声明。

## 文档与许可

- [文档导航](../../../docs/README.md)：配置、排查问题与开发。
- [终端集成](../../../docs/终端集成.md)：接入、恢复和验证。
- [功能与架构](../../../docs/功能与验证.md)：实现范围及证据。
- [自动更新](../../../docs/自动更新.md)、[CHANGELOG](../../../CHANGELOG.md)、[品牌来源](../../../assets/branding/README.md)。

补全引擎来自 [Amazon Q Developer CLI v1.6.0，提交 6d13844](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f)。保留 [MIT](../../../LICENSE.MIT)、[Apache-2.0](../../../LICENSE.APACHE) 和原版权声明，各组件按对应条款使用；`alacritty_terminal` 保留 Apache-2.0。Beluga 不沿用 AWS 品牌。用户提供的鲸尾图案没有单独授予再分发或商标权，代码许可证不等于额外品牌授权。[分享封面](../../../assets/branding/social-preview.png)提供[可编辑 SVG](../../../assets/branding/social-preview.svg)。
