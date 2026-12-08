---
title: Fig-Verge 开发与运行
type: doc
created: 2026-12-07
updated: 2026-12-07
---

# Fig-Verge

独立的 macOS 终端上下文补全应用。主窗口使用 Tauri，补全引擎与 React 候选列表迁自 Amazon Q Developer CLI `v1.6.0`。

## 开发

需要 Node.js 22、pnpm、Rust 1.91 或更新版本，以及 Xcode Command Line Tools。Cargo 使用兼容当前 Rust 的依赖解析策略，具体依赖以锁文件为准。

```sh
pnpm install --frozen-lockfile
pnpm build
pnpm test
cargo test -p fig-verge --test core
cargo build -p fig-verge --bins
pnpm tauri dev
```

主窗口采用侧栏分类设置页，提供通用、终端集成、权限和关于四类：

- **通用**：保存自动补全启停状态，展示引擎和会话状态，并保留一键连接 Terminal.app 的入口。关闭补全时隐藏候选、解除按键拦截并拒绝过期写回。
- **终端集成**：检测 Terminal.app、iTerm2、Ghostty，安装或移除所选终端的本地 zsh 自动接入支持，并提供打开与重新检测操作。安装状态以磁盘回读为准，不代表真实候选交互已经验收。
- **权限**：打开 macOS 辅助功能设置，返回应用后检查实际授权；提供当前应用定位入口。
- **关于**：显示实际版本、应用位置及上游许可说明。

安装支持会在用户 `.zshenv` 顶部加入独立管理区块，备份原文件，并在应用数据目录写入按终端启用的启动脚本。现有会话继续运行；新开的所选终端 zsh 会话会在 Fig-Verge 正在运行时自动接入。应用关闭或组件不可用时按原配置启动。SSH、tmux、screen 和其他 Shell 不在此入口的支持范围内。详细路径、恢复方式与验证状态见 [终端集成](docs/终端集成.md)。

定位需要 macOS 辅助功能权限。缺少权限时主窗口显示真实未授权状态，候选定位及写回保持禁用；实际交互证据见 [迁移覆盖](docs/迁移覆盖.md)。

## 本地应用包

```sh
pnpm build:app
```

首版生成用于本地验证的 **debug** 应用包，路径为 `target/debug/bundle/macos/Fig-Verge.app`。终端集成程序随应用放入 `Contents/Resources/bin/`。构建末尾会先签终端组件，再签主应用，绑定 bundle 标识、Info.plist 和资源，并运行严格签名验证。

默认使用本地 ad-hoc 临时签名，不会自动选择钥匙串中的证书。临时签名的代码身份可能随重新构建变化，旧辅助功能授权因此不能匹配新版。若系统开关已开但应用仍等待授权，请点击应用中的“显示当前应用”，在 macOS 辅助功能列表移除旧 Fig-Verge，再添加当前版本并授权。返回应用时会立即重新读取系统状态。

可以显式设置 `FIG_VERGE_SIGNING_IDENTITY` 使用有效的个人开发证书；没有该配置时保持临时签名，不自动使用公司证书。当前流程仍不包含 Developer ID 分发、公证或发布。

## 架构

| 组件 | 职责 |
| --- | --- |
| `packages/shell-parser` | Shell 语法、token、光标上下文与别名 |
| `packages/autocomplete-parser` | 规格加载、参数解析、动态规格与缓存 |
| `packages/autocomplete` | 动态生成器、条件候选、过滤排序、历史、插入及 React 界面 |
| `packages/api-bindings*`、`proto` | 保留原协议类型，在 Tauri 宿主中适配请求和订阅 |
| `crates/alacritty_terminal` | 原版虚拟终端网格与 OSC 697 命令边界 |
| `src-tauri` | Tauri 窗口、进程执行、设置、历史数据库、平台定位和会话路由 |
| `fig-verge-term` | 终端与子 Shell 之间的 PTY、按键交互及补全写回 |

补全规格优先读取本地应用目录 `specs/` 缓存，未命中时通过原上游 HTTPS 规格服务加载。规格可以执行动态生成命令，使用者应仅安装可信规格。AI 聊天、AWS 账号登录、遥测发送与自动更新未迁入。

原生适配提供 **macOS + zsh + Terminal.app / iTerm2 / Ghostty** 的实现路径。Shell 环境上报真实终端身份，通过焦点报告选择会话；标准辅助功能范围矩形不可用时，以实际文本视图和 PTY 网格后备定位。各终端的运行验收状态见 [终端集成](docs/终端集成.md)。其他 Shell、旧版输入法适配和远程场景仍需独立实现及证据。

## 来源与许可

上游：[aws/amazon-q-developer-cli，提交 6d13844d6546a5c29e7e121450af1130eb189e7f](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f)，核对日期：2026-12-07。保留 `LICENSE.MIT`、`LICENSE.APACHE` 及原文件版权声明。`alacritty_terminal` 按其原有 Apache-2.0 许可使用。当前产品暂名为 Fig-Verge，不沿用 AWS 产品标识。

逐项状态见 [迁移覆盖](docs/迁移覆盖.md)。任务与验证记录见 [迁移任务](tasks/tasks/migrate-core-completion.md)。
