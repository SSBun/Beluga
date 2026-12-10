<div align="center">
  <img src="src/assets/app-icon.png" width="112" height="112" alt="Beluga 鲸尾图标">
  <h1>Beluga</h1>
  <p><strong>面向 macOS 本地 zsh 的终端上下文补全应用。</strong></p>
  <p>在终端中输入命令，通过独立候选面板查看子命令、参数、文件和历史候选。</p>
  <p>
    <a href="src-tauri/tauri.conf.json"><img src="https://img.shields.io/badge/版本-0.2.5-blue" alt="版本 0.2.5"></a>
    <a href="#支持范围与限制"><img src="https://img.shields.io/badge/平台-macOS-silver" alt="平台 macOS"></a>
    <a href="LICENSE.MIT"><img src="https://img.shields.io/badge/上游许可-MIT%20%2F%20Apache--2.0-green" alt="上游许可 MIT 与 Apache-2.0"></a>
  </p>
  <p><a href="#快速开始">快速开始</a> · <a href="docs/终端集成.md">终端集成</a> · <a href="docs/README.md">文档导航</a> · <a href="#开发与反馈">开发与反馈</a></p>
  <p>文档：简体中文。应用界面支持十种语言。</p>
</div>

![Beluga 通用设置页：自动补全开关、引擎状态和终端连接入口](docs/images/settings-general.png)

*实际应用截图，采集于 2026-12-08。此图展示设置界面，不代表各终端的候选交互均已完成验收。*

## 项目状态

Beluga 是本地开发阶段的独立应用，主窗口使用 Tauri，候选界面使用 React。当前源码版本为 `0.2.5`（macOS 构建号 `7`），提供本地 debug 应用包构建方式。[GitHub Actions](https://github.com/SSBun/Beluga/actions) 提供双架构构建和标签发行；发行包采用 **ad-hoc 签名，未经 Apple 公证**，不需要付费 Apple 证书。首次从网上下载安装后，可能需要在「系统设置 → 隐私与安全」中手动允许；更新后辅助功能权限也可能需要重新授权。源码版本和发布资产的验签，不等于真实客户端升级已验收。版本变化见 [CHANGELOG](CHANGELOG.md)。

下载安装包请前往[最新 Release](https://github.com/SSBun/Beluga/releases/latest)，按芯片选择 `aarch64`（Apple Silicon）或 `x86_64`（Intel）的 ZIP，解压后将 App 复制到 Applications。`0.2.0` 没有更新公钥和 endpoint，需要手动安装一次新版。

## 核心能力

- **上下文候选**：复用上游命令规格、参数解析、动态生成器、过滤排序、文件与目录候选以及历史候选。
- **终端接入**：提供 Terminal.app、iTerm2、Ghostty、Rex 的检测、安装支持、移除支持和打开入口。新开的本地 zsh 会话可接入运行中的应用。
- **集中设置**：通用页管理补全开关和连接；终端集成页管理终端支持；权限页集中检查辅助功能状态、打开系统设置和定位当前应用；关于页展示版本与来源。
- **本地持久化**：设置和本应用会话的命令历史保存在本机。规格缓存未命中时会从上游 HTTPS 服务加载；这不是完全离线应用。

各功能的实现与验收状态见[功能与验证](docs/功能与验证.md)和[终端集成](docs/终端集成.md)。

## 快速开始

### 环境

| 依赖 | 要求 |
| --- | --- |
| 系统 | macOS；其他系统没有原生定位适配，最低系统版本尚未独立验证 |
| 终端与 Shell | Terminal.app、iTerm2、Ghostty 或 Rex，本地交互式 zsh |
| Node.js | 22 |
| pnpm | `9.11.0`，与 `package.json` 的 `packageManager` 一致 |
| Rust | `1.91` 或更新版本 |
| Apple 工具 | Xcode Command Line Tools；常规构建使用仓库已编译的图标资源 |

依赖安装和首次构建需要网络。更新原生图标另需 Xcode `actool` 等工具，见[品牌素材说明](assets/branding/README.md)。

### 从源码启动

在本地项目根目录 `Beluga` 中执行：

```sh
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm build` 先构建工作区依赖，再构建前端。开发启动前需单独构建 `beluga-term`，供原生宿主连接终端使用。`pnpm tauri dev` 会启动前端开发服务和原生应用。仅执行 `pnpm dev` 只启动前端服务，不能替代原生宿主。

### 构建本地应用包

```sh
pnpm build:app
open target/debug/bundle/macos/Beluga.app
```

`build:app` 会构建终端组件、生成 debug 应用包、签名并严格验证内外层组件。默认使用本地 ad-hoc 临时签名，不会自动选择钥匙串中的证书。应用包位于 `target/debug/bundle/macos/Beluga.app`；终端组件随包放入 `Contents/Resources/bin/`。

如需稳定的个人开发签名身份，可显式设置有效证书名称：

```sh
BELUGA_SIGNING_IDENTITY="你的个人开发证书名称" pnpm build:app
```

这不会完成 Apple 公证或发布。当前发行流水线也使用 ad-hoc 签名，下载后的首次打开需要用户自行允许；Tauri 更新归档的签名与 macOS 信任是不同机制。临时代码签名随重新构建可能变化，旧辅助功能授权不保证适用于新版。

### 首次使用

1. 启动 Beluga，在「终端集成」页为所用终端选择「安装支持」。
2. 在「权限」页打开 macOS 辅助功能设置，由本人为当前应用授权。若系统仍保留旧版本条目，可用「在 Finder 中显示」定位当前应用，移除旧条目后重新添加。
3. 返回 Beluga 检查实际权限状态，在「通用」页开启自动补全。
4. 新开所选终端的窗口或标签页，启动本地 zsh。输入命令后观察候选；已有 Shell 不会因此重新接入。

**安装影响**：安装支持会在 `~/.zshenv` 顶部加入独立的 `Beluga` 管理区块，备份原文件，并写入应用数据目录中的终端启动脚本。默认 Shell 不会被更改。移除最后一个终端的支持时仅移除该管理区块，现有会话继续运行。具体路径、失败恢复和手动编辑保护见[终端集成](docs/终端集成.md#文件与恢复)。

缺少辅助功能权限时，候选定位与写回保持禁用。当前仍缺少新版授权后逐终端的完整候选交互证据，不能把「已安装支持」或「已连接」视为交互验收通过。

## 常用操作与配置

关闭主窗口只会隐藏窗口，Beluga 和终端服务会继续运行。点击菜单栏鲸尾图标可打开 macOS 原生浮动菜单：状态区开关可直接启停自动补全，「设置…」恢复主窗口，「退出 Beluga」结束应用；点击菜单外部或按 Esc 收起菜单。快捷开关与主窗口使用同一份设置。弹出容器和玻璃材质由 AppKit 提供，菜单内容继续使用 React。

「检查更新…」和「关于」页现在打开 Tauri Updater 更新窗口，支持纯文本更新说明、下载进度、取消和重试。下载验签通过后，由用户选择「重启并更新」。后台检查默认在启动约 30 秒后及每 24 小时执行，可关闭；无更新或后台检查失败时不弹窗。客户端使用固定的 GitHub 更新清单和仓库内公钥；尚无正式 Release 或网络失败时会明确显示检查错误，不会假报「已是最新」。免费分发、更新清单和真实升级要求见[自动更新](docs/自动更新.md)。

| 目标 | 入口或位置 |
| --- | --- |
| 开启或关闭候选 | 「通用」→「自动补全」；关闭后隐藏候选并停止按键拦截 |
| 管理终端支持 | 「终端集成」→ 对应终端的安装、移除、打开及重新检测操作 |
| 检查或恢复授权 | 「权限」→「重新检测」「设置权限」「在 Finder 中显示」 |
| 用户设置 | `~/Library/Application Support/Beluga/settings.json` |
| 本地运行状态 | `~/Library/Application Support/Beluga/state.json` |
| 本应用命令历史 | `~/Library/Application Support/Beluga/history.sqlite` |
| 命令规格缓存 | `~/Library/Application Support/Beluga/specs/` |

Beluga 的 macOS bundle ID 为 `com.ssbun.beluga`，终端辅助程序为 `beluga-term`。首次启动会创建独立应用数据目录。终端支持和辅助功能权限需在当前应用中设置。

### 命令行诊断

在 Beluga 的「终端集成」页点击「安装 beluga 命令」，然后新开一个本地 zsh 会话。

```sh
beluga status
beluga doctor
beluga doctor --fix
```

`status` 检查本机服务是否响应。`doctor` 检查终端辅助程序、Shell 启动入口和应用的辅助功能权限。`doctor --fix` 会备份可确认由 Beluga 生成的启动脚本，再修复其中的旧应用路径。需要手动处理的项会给出位置和说明。

命令安装在 `~/.local/bin/beluga`，安装程序会在 zsh 启动文件中将该目录追加到 `PATH`。终端输出使用英文，在交互终端显示颜色。重定向输出或设置 `NO_COLOR` 时使用纯文本。服务可用或检查通过时返回 `0`，有问题时返回 `1`。

## 支持范围与限制

- 当前实现面向 macOS、本地 zsh、Terminal.app / iTerm2 / Ghostty / Rex；Rex 仅覆盖运行 Beluga 的本机会话；SSH、tmux、screen、其他 Shell、Linux 和 Windows 不在当前原生入口支持范围内。
- 规格能执行动态生成命令，应仅使用可信规格。缓存未命中时访问原上游规格服务；上游网络或规格变化可能影响候选。
- AI 聊天、AWS 账号登录、遥测发送及旧 InputMethodKit 输入法扩展没有迁入。自动更新已增加独立接入，正式发布源和真实 A → B 升级仍需按[自动更新](docs/自动更新.md)完成配置与验收。
- 应用重启后，既有代理不会自动重新连接；原 Shell 继续运行，需要新开终端会话。
- 多个同类会话焦点不明、命令执行中、权限缺失或无法取得有效位置时，会限制候选显示和写回。
- Terminal.app、iTerm2、Ghostty 的真实会话接入有历史验证记录；新版授权后的定位、选择、写回及跨窗口焦点切换仍待逐项验收。详见[当前验证](docs/终端集成.md#当前验证)。

## 开发与反馈

常用开发检查：

```sh
pnpm check
pnpm build
```

前者检查 TypeScript 类型，后者构建工作区和前端；两者不等于原生应用构建或真实候选交互验证。测试命令由 `package.json` 和 Rust 项目配置定义，应按需要单独运行；本次文档与目录更名没有运行测试套件。

| 组件 | 职责 |
| --- | --- |
| `packages/shell-parser` | Shell 语法、token、光标上下文与别名 |
| `packages/autocomplete-parser` | 规格加载、参数解析、动态规格与缓存 |
| `packages/autocomplete` | 生成器、候选排序、历史、插入与 React 候选界面 |
| `packages/api-bindings*`、`proto` | 应用通信的消息类型、请求和订阅 |
| `crates/alacritty_terminal` | 虚拟终端网格与 OSC 697 命令边界 |
| `src-tauri` | 原生窗口、进程、持久化、定位、会话路由及终端 PTY 组件 |

问题反馈：[GitHub Issues](https://github.com/SSBun/Beluga/issues)。交接问题时，请附上应用版本、macOS 与终端版本、复现步骤、预期与实际结果、使用的签名方式及授权状态；分享前移除命令历史、私人路径、账号与密钥。修改代码时保留上游版权声明，区分源码实现、构建结果和实际运行观察。

## 文档导航

- [文档首页](docs/README.md)：按使用、排障和开发定位资料。
- [终端集成](docs/终端集成.md)：接入流程、文件变更、恢复与运行边界。
- [功能与验证](docs/功能与验证.md)：实现位置、验证记录和当前限制。
- [品牌素材](assets/branding/README.md)：鲸尾原图、图标源资源、分享封面与维护方式。

## 来源与许可

补全引擎来自 [Amazon Q Developer CLI `v1.6.0` 的固定提交](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f)。本项目保留 [MIT 许可证](LICENSE.MIT)、[Apache-2.0 许可证](LICENSE.APACHE)及原文件版权声明，各组件按其相应条款使用。`alacritty_terminal` 保留其 Apache-2.0 许可。Beluga 不沿用 AWS 产品标识。

鲸尾原图由用户提供，项目未单独声明品牌素材的再分发或商标授权；代码许可证不应被理解为额外品牌授权。品牌说明见[素材来源](assets/branding/README.md#来源)。

## README 交付边界

当前按项目中文文档规则维护简体中文 README。标准要求的其余九种语言版本尚未交付，未设置无目标的语言切换链接。品牌图标及真实设置页截图已接入；[媒体分享封面](assets/branding/social-preview.png)及其[可编辑源文件](assets/branding/social-preview.svg)已保存。源码仓库为 [SSBun/Beluga](https://github.com/SSBun/Beluga)，GitHub Social preview 尚未上传或配置；本地预览不能替代 GitHub 页面的实际渲染与分享元数据核验。
