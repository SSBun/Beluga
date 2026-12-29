<div align="center">
  <img src="../../../src/assets/app-icon.png" width="72" height="72" alt="Beluga 白鲸图标">
  <h1>Beluga</h1>
  <p><strong>少打字，少记命令，专注手头的工作。</strong><br>为 Mac 上的 Zsh 提供 IDE 式自动补全。<br>在熟悉的终端里选 Git 分支、查参数用法，或找回上周构建成功的命令。</p>
  <p>
    <a href="https://github.com/SSBun/Beluga/actions/workflows/ci.yml"><img src="https://github.com/SSBun/Beluga/actions/workflows/ci.yml/badge.svg?branch=main" alt="CI"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/github/v/release/SSBun/Beluga" alt="GitHub Release"></a>
    <a href="https://github.com/SSBun/Beluga/releases/latest"><img src="https://img.shields.io/badge/platform-macOS-silver" alt="macOS"></a>
    <a href="../../../LICENSE.MIT"><img src="https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-green" alt="MIT / Apache-2.0"></a>
  </p>
  <p><strong>下载 macOS 版 · v1.1.2</strong><br><a href="https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_aarch64.zip"><strong>Apple Silicon (M1+)</strong></a> · <a href="https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_x86_64.zip"><strong>Intel</strong></a> · <a href="#第一次补全">快速上手</a></p>
  <p><a href="../../../README.md">English</a> · <a href="README.md"><strong>简体中文</strong></a> · <a href="../zh-TW/README.md">繁體中文</a> · <a href="../ja/README.md">日本語</a> · <a href="../ko/README.md">한국어</a> · <a href="../de/README.md">Deutsch</a> · <a href="../fr/README.md">Français</a> · <a href="../es/README.md">Español</a> · <a href="../pt-BR/README.md">Português (Brasil)</a> · <a href="../ru/README.md">Русский</a></p>
  <p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4"><img src="../../images/beluga-completion.webp" width="840" alt="Beluga 展示 Git 命令、本地分支、pnpm 脚本和参数说明"></a><br><sub>Beluga 展示 Git 命令、本地分支、pnpm 脚本和参数说明 · <a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-completion.mp4">MP4</a></sub></p>
</div>

## Beluga 能帮你省下哪些操作？

| 想做什么 | 试试看 |
| --- | --- |
| 找一个记不全的选项 | 输入 `git status --`，边选边看说明 |
| 切回某个分支 | 输入 `git switch `，从当前仓库的本地分支里选 |
| 运行项目脚本 | 输入 `pnpm run `，查看项目 `package.json` 中的脚本 |
| 进入很深的目录 | 输入 `cd `，逐层选中目录，用 Tab 补齐 |
| 找回上周运行过的命令 | 按 `Ctrl+R`，按项目、日期或执行结果筛选 |
| 接着做下一步 | 如果你经常在 `git add` 后运行 `git commit`，Beluga 可以根据本机历史给出建议，由你决定何时执行。 |

## 第一次补全

Beluga 是一个 macOS 菜单栏应用。在 **Terminal.app、iTerm2、Ghostty、Kaku 和 Rex** 里打开 Zsh，就能在光标旁看到补全建议。你可以继续使用自己的提示符、配色和终端布局。

**下载 macOS 版** · [Apple Silicon (M1+)](https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_aarch64.zip) · [Intel](https://github.com/SSBun/Beluga/releases/download/v1.1.2/Beluga_1.1.2_x86_64.zip) · [其他版本](https://github.com/SSBun/Beluga/releases/latest)

> **安装前请留意**　此版本采用临时签名，尚未通过 Apple 公证。首次打开时，macOS 可能要求你在「隐私与安全性」中手动允许。安装终端支持会先备份已有的 `~/.zshenv`，再添加一段由 Beluga 管理的启动配置。默认 Shell 保持不变。

1. 解压，把 `Beluga.app` 拖到「应用程序」并打开。
2. 在「终端集成」中找到你使用的终端，点击「安装支持」。
3. 从「权限」打开 macOS 辅助功能设置，授权当前的 Beluga。回到「通用」，确认「自动补全」已开启。
4. 新开一个 Zsh 标签页，输入 `git sta`。选中 `status`，按 Tab。看到命令行变成 `git status`，就可以开始用了。

<details>
<summary>没有出现候选，或想撤销终端集成？</summary>

先确认 Beluga 正在运行，当前窗口使用的是受支持的终端和 Zsh。若更新后面板消失，检查「辅助功能」中授权的是否是当前安装的应用。

如果已在「终端集成」里安装命令行工具，可在新标签页运行 `beluga doctor` 检查服务、启动脚本和权限。移除最后一个终端的集成时，Beluga 会移除自己管理的配置块。手动修改过启动文件时，请先看[恢复说明](../../终端集成.md)。

</details>

### 终端与兼容性

未保存模式时，新开的 Zsh 会话默认使用实验性 ZLE，由 Zsh 直接启动外部命令。如果面板没有出现或插件冲突，可在「终端集成」中切换到 PTY，再新开标签页。

## 使用指南与快捷键

<details>
<summary><strong>在命令行里查用法</strong></summary>

## 在命令行里查用法

选中一条命令，就能在候选旁查看用法。你可以在「通用 → 命令文档预览」里开关这项功能。遇到不熟悉的参数，可以先读本机 `man` 手册摘录，再从 [tldr-pages 示例](../../内置命令示例.md)里复制一条命令，按自己的需要修改。文档内容取决于命令和本机可用的手册。

常用的 [Fig 补全规格](../../内置补全规格.md)和示例随应用提供。第一次使用也能离线查看内置内容。动态建议可能调用本机会联网的工具。

### 让建议跟着项目走

同样输入 `git `，Beluga 可以优先显示你在当前目录用过的命令。输入 `git add ` 时，还能看到工作区内的文件建议。换到另一个项目，命令面板会根据附近的 `package.json` 和锁文件列出相应的 npm、pnpm 或 Yarn 脚本。

在「通用」里选择 Classic 或 Modern，随时切换十种界面语言。暂时不需要建议时，可直接从菜单栏关闭补全。

<p><a href="https://raw.githubusercontent.com/SSBun/Beluga/main/docs/images/beluga-npm.mp4">观看 npm 自动补全演示（11 秒，1080p）</a></p>

</details>

<details>
<summary><strong>智能历史与下一条命令 · 把长命令存成可编辑的片段</strong></summary>

## 从上次停下的地方继续

### 智能历史与下一条命令

只记得上周有一条构建命令成功了？按 `Ctrl+R`，把范围切到「当前项目」，再选「近 7 天」和「成功」。按 `Ctrl+F` 收藏选中的命令，或按 `Ctrl+T` 把它整理成片段。

如果你经常在 `git add` 后运行 `git commit`，Beluga 可以根据本机历史、项目和上一条命令的结果预测下一步。接受预测只会填入命令。你可以单独重置预测，保留命令历史。

### 命令面板与快捷键

| 默认按键 | 在本地 Zsh 中的作用 |
| --- | --- |
| `Ctrl+G` | 打开命令面板，搜索历史、收藏、预测、项目脚本、片段和已登记的 CLI |
| `F2` | 在命令面板中切换候选来源 |
| `Enter` / `Esc` | 在面板中填入选中项，或退出并恢复原来的草稿和光标 |
| `Ctrl+R` | 打开历史搜索 |
| `Ctrl+X`，再按 `n` | 接受下一条命令预测 |

在「快捷键」里可以录制、停用或重置面板、历史搜索和接受预测的按键。新开终端会话后生效。已有的自定义 Zsh 绑定优先。

### 把长命令存成可编辑的片段

在「命令片段」中新建一个片段，触发词用 `glog`，模板填入下面这行。

```text
git log --author="${1:名字}" --since="${2:1 week ago}" --oneline${0}
```

在终端输入 `glog` 并接受片段，就可以直接改作者。按 Tab 跳到时间范围，按 Shift+Tab 返回。`${0}` 指定最后的光标位置。片段支持 JSON 导入和导出，也可以限定在某个项目及其子目录里使用。

</details>

<details>
<summary><strong>远程补全 (实验性功能)</strong></summary>

## 远程补全

在「终端集成」安装 `beluga` 命令行工具，新开标签页，在「SSH 远程补全」确认已开启面板，然后连接可信的 Linux 主机。

```sh
beluga ssh user@host
```

输入 `docker lo`，从候选里选 `logs`。如果想列出所有容器，输入 `docker container ls --al` 就能看到 `--all` 的含义。

| `docker lo` | `docker container ls --al` |
| :---: | :---: |
| ![远端补全列出 load、login、logout 和 logs](../../images/docker.png) | ![远端补全显示 --all，用于列出所有容器](../../images/nested2.png) |

**实验性功能**　命令和选项来自内置规格，文件和目录由远端 Zsh 查找。静态建议不代表远端已装有对应工具。当前支持单层连接，需要远端允许 SSH Unix 套接字转发。无需常驻服务，普通 `ssh` 的行为保持不变。[查看连接要求与授权范围](../../终端集成.md#ssh-远程补全原型)

远端用 `Ctrl+N` / `Ctrl+P` 选择，Tab 插入，`Ctrl+G` 关闭面板。远端快捷键受现有 Zsh 绑定影响。关闭 SSH 开关只影响新连接。

</details>

<details>
<summary><strong>自定义补全 · 给团队工具加补全</strong></summary>

## 自定义补全

### 用可视化编辑器或 JSON 定义规则

假设团队用 `mycli deploy --env` 选择部署环境。把下面的规则保存成 JSON 文件，在「补全扩展」中导入、检查并启用。输入 `mycli deploy --env pr` 时，候选里就会出现 `production`。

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

导入的规则默认关闭。规则不能执行任意脚本，列举目录需要单独授权。你也可以从[社区规则示例](../../../extensions/README.md)开始。

### 让现有工具提供参数说明

- **读取本机帮助**　在「补全扩展 → 可信命令行工具」填写程序的绝对路径。点击读取或刷新时，Beluga 会以当前用户权限运行该程序的 `--help`。平时补全使用已保存的结果。只添加你信任的程序。
- **用 AI 起草规则**　点击扩展页的问号，复制生成提示词。你可以把脱敏后的帮助文本交给自己选择的助手，再检查并导入它生成的 JSON。Beluga 不会自动上传这些内容。
- **在 SSH 中使用**　默认不共享自定义规则。若要让这次连接查询 `mycli` 的全局静态候选，先启用该全局规则，再运行 `beluga ssh --extension mycli user@host`。项目规则和本机目录权限不会随连接共享。

<p align="center"><img src="../../images/custom.png" width="360" alt="SSH 会话中 mycli 的环境参数补全为 production"></p>

</details>

<details>
<summary><strong>在多台 Mac 间同步</strong></summary>

## 在多台 Mac 间同步

在「同步」中选择由云盘管理的文件夹。第一台 Mac 创建同步目录，另一台加入。默认使用加密格式，请把恢复密钥单独存放在密码管理器里。文件由你已有的云盘工具传输。

- 可同步界面语言、补全样式、文档开关和快捷键。全局片段和全局扩展需要单独选择。
- 可以立即同步，也可以每 30 秒检查一次目录。发生冲突时，选择要保留的版本。
- 命令历史、项目作用域和可信 CLI 授权留在本机。明文 JSON 仅适合可信私有目录，有读取权限的人能看到内容，有写入权限的人能更改内容。

同步默认关闭。跨两台实体 Mac 的云盘传输尚未完整验证，首次使用前请先备份。[查看同步指南](../../多设备同步.md)

</details>

<details>
<summary><strong>使用统计</strong></summary>

## 使用统计

过去一周，你最常接受的是历史命令，还是路径建议？在「使用统计」里切换近 7 天、近 30 天或全部时间，查看补全次数、节省的输入字符、活跃天数和来源分布。预计节省时间按每秒输入 4 个字符估算。

<p align="center"><img src="../../images/usage.png" width="580" alt="使用统计页面，按日期显示补全趋势，按来源显示占比"><br><sub>使用统计界面，图中为演示数据。</sub></p>

</details>

<details>
<summary><strong>隐私、权限与更新</strong></summary>

## 隐私、权限与更新

| 你关心的内容 | Beluga 如何处理 |
| --- | --- |
| 辅助功能 | 识别活动终端，在输入位置附近显示面板。权限缺失或焦点不明确时，建议和插入可能受限。 |
| 智能历史 | 开启记录后，执行过的命令和工作目录保存在本机。可调整保留期限、关闭历史排序或清除记录。关闭记录不会自动删除旧数据。 |
| 隐私模式 | 暂停历史记录、历史推荐和使用统计，隐藏已有历史。手动退出或重启应用后恢复原设置。Zsh 仍可能自行记录命令。 |
| 使用统计 | 默认开启。仅在本机按日期和来源汇总次数与字符数，不保存命令或路径。可以单独暂停或清空。 |
| 联网 | 动态工具、SSH、更新检查和所选云盘可能访问网络。旧版 v0.3.0 还会联网获取缺少的补全规格。 |

自动更新默认关闭。开启后，Beluga 在后台检查、下载并验证更新，等你正常退出时安装。下次手动打开就是新版本。你也可以从菜单栏或「关于」手动检查。[了解自动更新](../../自动更新.md)

</details>

<details>
<summary><strong>检查终端连接</strong></summary>

## 检查终端连接

Beluga 重启后，支持重连的本地终端助手会尝试恢复连接。「开发者」页可以查看会话、工作目录和运行状态。更新了助手或 Shell 集成后，已有标签页不会自动换用新程序，请新开标签页。

| 命令 | 用途 |
| --- | --- |
| `beluga status` | 检查本地服务是否可用 |
| `beluga doctor` | 检查终端助手、启动配置和辅助功能权限 |
| `beluga doctor --fix` | 备份可识别的生成脚本，尝试修复旧的应用路径 |

</details>

## 参与开发

第一次贡献可以从一条你熟悉的 CLI 规则开始。附上输入示例、期望候选和工具版本，方便其他人复现。遇到补全问题时，请在 [GitHub Issues](https://github.com/SSBun/Beluga/issues) 提供 macOS、终端和 Beluga 版本。提交截图或日志前请移除账号、密钥、私人路径和命令历史。

<details>
<summary><strong>从源码运行</strong></summary>

### 从源码运行

准备 Node.js 22、pnpm 9.11.0、Rust 1.91 或更高版本，以及 Xcode Command Line Tools。首次安装依赖需要联网。

```sh
git clone https://github.com/SSBun/Beluga.git
cd Beluga
pnpm install --frozen-lockfile
pnpm build
cargo build -p beluga --bin beluga-term
pnpm tauri dev
```

`pnpm dev` 只启动前端。需要本地调试应用包时运行 `pnpm build:app`。提交更改前运行 `pnpm check` 检查语言资源和 TypeScript。

[文档索引](../../README.md) · [终端集成](../../终端集成.md) · [自动更新](../../自动更新.md) · [架构与验证](../../功能与验证.md)

</details>

## 致谢与许可

Beluga 的补全引擎源自 [Amazon Q Developer CLI v1.6.0](https://github.com/aws/amazon-q-developer-cli/tree/6d13844d6546a5c29e7e121450af1130eb189e7f)。感谢 [Fig](https://github.com/withfig/autocomplete)、[Alacritty](https://github.com/alacritty/alacritty)、[Tauri](https://github.com/tauri-apps/tauri) 和 [tldr-pages](https://github.com/tldr-pages/tldr) 社区。

项目代码采用 [MIT](../../../LICENSE.MIT) 或 [Apache-2.0](../../../LICENSE.APACHE) 许可。第三方组件与素材遵循[各自的许可条款](../../../public/licenses/)，其中 tldr-pages 示例采用 [CC BY 4.0](../../../public/licenses/tldr.md)。代码许可不额外授予白鲸图形的再分发权或商标权。
