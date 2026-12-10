# 接入 Tauri 自动更新与纯文本更新面板

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-10 12:15) |
| Artifacts | [Artifacts](../artifacts/integrate-beluga-tauri-updater/) |
| Kind | Task |

## Target

- [ ] T1: Beluga 接入 Tauri Updater，支持手动和自动检查、下载进度、失败重试及用户确认后安装重启。
- [x] T2: 集成已确认的 Beluga 更新面板，更新说明仅呈现纯文本，正确展示发现更新、下载中、准备重启、已是最新和失败状态。
- [x] T3: 完成接入所需更新源和签名配置及允许的构建检查，明确实际升级验证结果或尚缺的发行条件，不发布远端版本。

## Scope

按用户确认接入 Tauri Updater 与已确认纯文本面板；仅本地修改和检查，不发布远端、不安装真实更新。保护当前既有未提交改动。

## Plan

1. Rust 更新模块统一持有检查、下载、取消、安装和事件状态；独立窗口负责显示，菜单与关于页负责入口。
2. 复用设置文件保存自动检查偏好；后台无更新或失败不弹窗，发现更新时显示面板。
3. 使用官方签名验证，不给补全窗口开放更新安装入口；更新说明以 React 文本呈现。
4. 补充 release 更新包构建入口：要求 HTTPS endpoint、Tauri 公钥和私钥、Apple 正式签名配置，独立构建 release 终端组件。开发包没有这些配置时显示明确未配置状态。
5. 类型检查、Rust check、前端和本地应用构建、浏览器及可用的运行验证；不运行测试套件。
6. R2 必须独立复核，但本会话没有可用的新鲜只读 Reviewer 调用工具；完成可执行接入及自检后保留该阻塞，不用自审替代。

## Decisions

以官方 updater 插件为唯一下载、验签和安装实现，Rust 保存已下载的验签字节，用户选择安装后才写入 App 并请求重启。保持 bundle ID 和现有数据目录。发行公钥和 endpoint 由 release 构建配置注入；不伪造发布仓库或生成远程发行。

## Execution Log

### 001 — 当前基线和能力预检

当前工作区包含既有 CLI、语言、状态菜单等未提交改动。已读取现有启动、状态菜单、设置存储、窗口权限和构建脚本。当前 Rust 1.91，已安装 updater 2.14.0 声明 Rust 1.90；在线指南要求 1.94，需以锁定版本实际构建为准。Git 没有 remote，当前只向 SSBun/Beluga 查询版本。没有现成更新公钥与清单。可用工具中没有新鲜独立 Reviewer，MCP 搜索也无匹配工具；该能力缺口阻止最终 R2 完成，不阻止已授权实现。

### 002 — 本地接入与自检

最终锁定官方 updater 2.14.1（crate 声明 Rust 1.90），复用 Rust 端官方检查、下载和安装 API。独立窗口与关于页／状态菜单入口已接通，下载候选、已验签字节、取消与互斥操作由 Rust 保存；关闭只隐藏窗口。自动检查在启动 30 秒后和每 24 小时执行，偏好复用 settings.json。后台无更新或失败不弹窗。前端仅更新窗口允许发起下载和安装，未开放 updater 插件直接权限。更新说明使用 React 文本渲染。

TypeScript 检查、发行脚本单独类型检查及 Rust locked check 已通过，前端构建通过。此前首次本地 App 构建和 ad-hoc 签名验证通过；最终版本重建结果另附后续记录。没有运行测试套件，没有重启仍在运行的旧 Beluga，避免打断现有终端代理连接。

实际 React 面板在浏览器使用临时模拟 IPC 核对：五种主状态及未配置、验签中、安装中状态；下载映射、取消、失败重试、安装命令映射；未知总大小进度；偏好开关；HTML 标签按字面显示；最小 420×420 俄文界面和长说明无横向溢出且操作区可见。截图位于 [evidence](../artifacts/integrate-beluga-tauri-updater/evidence/)。这些是前端观察，不证明原生后端或真实安装已运行。临时 Vite 服务与浏览器核对页已关闭。

发行脚本新增 HTTPS endpoint／公钥／私钥／Developer ID／公证凭据前置检查，正式构建需要显式 --notarize，不执行 GitHub 发布。无配置调用已确认在 BELUGA_UPDATE_ENDPOINT 缺失处停止。环境只检查存在性，未输出密钥；四项相关发行变量均未配置，钥匙串 Developer ID Application 身份数为 0。未创建密钥、上传公证或发布远端。正式签名、公证与 A → B 升级均待补齐条件后验证。

### 003 — 最终构建

最后的 TypeScript、发行脚本类型检查、Rust locked check、git diff --check 均通过；最终 pnpm build:app 已重新完成，App 约 62.67 MiB。再次 codesign --verify --deep --strict 通过，主程序与内置 beluga-term 均为 arm64，版本 0.1.0、标识 com.ssbun.beluga；签名仍为 ad-hoc。完整观察与限制见 [自检证据](../artifacts/integrate-beluga-tauri-updater/evidence/verification.md)。

## Task Summary

**原生更新器**：[src-tauri](../../src-tauri/) 新增 Rust 更新状态机、官方插件与窗口权限，接通启动、状态菜单及设置偏好，移除旧 GitHub 版本比较路径；同步生成的 Tauri schema 和 Cargo 锁定依赖。

**更新界面**：[src](../../src/) 新增实际更新面板、纯文本说明、进度和失败交互，加入关于页入口及十种语言文案；保留独立设计预览。

**发行入口**：[scripts](../../scripts/) 新增当前架构 release 终端组件签名、公证与更新归档／清单生成入口；[自动更新说明](../../docs/自动更新.md) 和 README 说明配置、发布顺序、重启影响和真实验收边界。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | A | 复用官方插件和既有设置文件，单一 Rust 状态由窗口消费；无自定义下载／验签／安装器。 | 需要独立面板、发行入口和语言资源；未引入通用更新基础设施。 |
| 稳定性 | B | 类型检查、Rust check 和前端构建通过；UI 模拟 IPC 覆盖主要状态、取消、重试与文本安全边界。 | 未运行新原生包及签名下载／安装，缺独立 Reviewer，不能判定生产升级路径通过。 |
| 完整性 | B | 接入代码、面板、偏好、权限、发行配置入口与说明已交付。 | 未提供正式 endpoint／密钥，当前无 Developer ID 身份；真实 A → B 与独立复核未完成，任务需保持阻塞。 |

## Block

- Reason: 原生后端与真实 A → B 升级尚未验证；正式 endpoint、公钥、签名私钥和 Developer ID 身份未配置；当前会话没有新鲜只读 Reviewer 启动工具，无法完成 R2 独立复核。
- Unblock when: 具备可用独立 Reviewer 工具后，对已固定源码完成复核与修复；在可运行新原生包的环境验证入口／偏好／窗口，并补齐真实 HTTPS 服务、密钥和正式签名条件完成两版本升级验收。远端发布和具体安装动作仍按已有范围与实际授权处理。

## Result

- T2: 实际 React 面板已接入源码，浏览器模拟 IPC 核对五种状态、纯文本 HTML 字面呈现和最小窗口布局；尚未验证原生窗口。见 evidence/verification.md。
- T3: 类型检查、Rust locked check、前端及最终本地 App 构建通过；正式构建入口缺配置时拒绝执行，缺 endpoint／密钥／Developer ID，未上传或发布，真实升级未验证。见 evidence/verification.md。
- Review gate: Required — 安装更新属于 R2；本会话缺少独立 Reviewer 启动工具，复核义务保留。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 跨 Rust 状态机、窗口权限、签名下载、应用替换及重启链路；真实后端／升级和独立复核未验证，不能使用低风险豁免。
- Snapshot: snapshot:tasks/artifacts/integrate-beluga-tauri-updater/evidence/82c8d70c1360dbfd60fba13b80af61be5a995c05383f9824707859068468a7d7.json#82c8d70c1360dbfd60fba13b80af61be5a995c05383f9824707859068468a7d7
- Evidence: tasks/artifacts/integrate-beluga-tauri-updater/evidence/verification.md；Execution Log 002–003；T1 尚未完成运行验收。
- Task fingerprint: 69e82bda17ed5e362a4955c05e435f81953a0724f4eb1b358deac13f3abcf655
