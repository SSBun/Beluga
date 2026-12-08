# 增加可拖动应用图标的授权引导浮窗

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-07 21:14) |
| Artifacts | [Artifacts](../artifacts/permission-guide-file-drag/) |
| Kind | Task |

## Target
- [x] T1: 点击设置权限时，同时打开 macOS 辅助功能页面和独立授权引导浮窗，方便与系统设置并排操作
- [ ] T2: 用户可从浮窗的应用图标拖出当前实际运行的 Fig-Verge.app 文件，加入系统授权列表
- [ ] T3: 浮窗显示实际系统授权状态并可移动、关闭，保留现有设置与终端集成功能；系统授权由用户本人完成，不把拖动完成当作授权成功

## Scope

沿用 Tauri、Rust 与 React 的现有架构。拖动负载只能是当前运行的应用包，使用原生文件 URL 和 Copy 操作，不移动应用、不接受前端传入的任意文件路径，不代替用户授权系统权限。

## Plan

1. 建立独立授权浮窗与系统设置旁的定位，所有设置权限入口沿用统一流程。
2. 接入当前应用包的原生文件拖动和实际权限状态，保留 Finder 备用入口。
3. 完成类型/原生检查、构建与实际浮窗/原生拖动验证；不自动修改 macOS 授权。
4. 自检后执行 R2 独立只读审查，再完成最终核验。

## Decisions

用户本轮 yes 接受完整浮窗与原生文件拖动 Target。采用固定版本 drag 2.1.1 的 Rust API，不开放通用前端文件拖动接口。配置独立 Reviewer，工具仅 read/grep/find/ls，排除 shell 与写工具；主 Agent 负责快照哈希核验。Task focus 仍受 MyWiki 会话绑定限制，使用显式 Fig-Verge 工作区 CLI 管理原记录。

## Execution Log

### 001 — 方案与前置能力

已核对 drag-rs 的 Tauri 支持、Files 负载与默认 Copy 模式，以及 macOS 实现创建真实 NSURL 拖动项的路径。采用应用自身图标作预览，当前应用路径由原生进程定位。设置旁定位只读取窗口元数据，不依赖尚未获得的辅助功能权限。原始 crates.io HTTP 查询被拒绝，改用官方文档和公开源码核对版本与 API。

### 002 — 实现与构建

新增 React 引导界面、原生窗口和固定自身应用文件的拖动接口，收紧调用窗口及操作类型。设置权限与 Finder 定位入口共用实际应用包定位。完成类型检查、原生编译、构建与严格 adhoc 签名验证。没有运行单元测试或测试套件。

### 003 — 可观测结果与阻塞

实际点击入口同时打开 Accessibility 页面与引导窗，窗口之间间距 16。原生文件拖动未完成：后台输入无效果；前台输入后拖动粘贴板只有计数变化、无目标文件 URL，应用主线程停在 macOS 文件访问安全凭据签发调用。已重启本轮应用恢复界面。系统同时存在 Nacre 桌面访问提示，直接因果关系待确认。后续标题拖动又被 Cua 以 universalAccessAuthWarn 系统授权提示为由拒绝，未发送输入。没有替用户处理提示，也没有换工具绕过拒绝。

完整证据见 [验证记录](../artifacts/permission-guide-file-drag/evidence/验证记录.md)。原生文件拖动、移动/关闭/重开、授权后真实状态与完整保留性核验仍未通过。R2 独立审查未派发，Required 义务保留；不能把构建和截图当作完成。

## Self Assessment

| 维度 | 评级 | 依据和证据 | 限制 |
| --- | --- | --- | --- |
| Simplicity | A | 使用既有 Tauri 与原生 drag crate；文件路径固定为当前进程应用包，仅 Copy，窗口权限最小化 | 图标 PNG 编码与既有文件图标接口有少量重复；未引入通用前端文件接口 |
| Stability | C | 类型、编译、签名、窗口展示通过，但实际拖动后主线程阻塞，已通过重启恢复 | 阻塞点在系统文件访问凭据签发；与系统提示关系待确认，不能认定稳定 |
| Completeness | B | 界面、原生入口与实际未授权状态已实现，T1 有运行证据 | T2 与 T3 关键验收及 R2 独立审查缺失，任务必须阻塞而非完成 |

## Block

当前原生文件拖动未能取得完整负载，系统文件访问检查与系统提示尚未处理；Cua 拒绝后续浮窗移动输入。需要用户本人处理当前系统权限提示，再检查阻塞是否解除；若仍存在，继续调查系统安全凭据签发，不能预设根因。不得代点授权或绕过自动安全检查。

## Recovery Checkpoint

2026-12-08 图标接入更新：应用图标资源、App.tsx、PermissionGuide.tsx 的占位图和 style.css 已变更，应用包已重新构建。原快照与界面证据仅代表历史版本。续作必须针对新包刷新自检与快照，R2 Required 义务和系统提示阻塞保持不变。

2026-12-08 按 Apple 图标 SOP 进一步修正图标裁边：图标资源、应用资源封装与签名再次更新，最终常用包仍为 `target/debug/bundle/macos/Fig-Verge.app`，最新运行 PID 97525、主窗口 83514。此次只编译图标资源并重封装，未修复原生文件拖动，也未操作系统授权。恢复时重新发现进程和引导窗口；旧资源快照继续仅作历史证据，Blocked、R2 Required 与原有安全边界保持不变。

代码及最终包保留在当前 Fig-Verge 工作区。当前应用包为 `target/debug/bundle/macos/Fig-Verge.app`，恢复后 PID 81165、主窗口 80683、引导窗 80695；续作必须重新发现。用户已接受原 Target，不重问同一目标。先只读复查系统提示与应用状态，在当前允许范围完成剩余真实文件拖动、状态、窗口移动/关闭/重开与保留性检查，再刷新自检、快照、R2 独立只读审查和最终验证。若再次被安全检查拒绝，停止该输入路线并报告，不换方法规避。

## Result

- T1: 实际点击设置权限打开 Accessibility 与独立浮窗；窗口间距 16，见 tasks/artifacts/permission-guide-file-drag/evidence/验证记录.md。其余 Target 未通过。
- Review gate: Required — 保留 R2 独立只读审查义务。先解除系统权限/工具安全阻塞并完成剩余自检，当前没有派发或通过审查。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Stale
- Reason: 原生文件拖动与 AppKit 窗口边界必须独立审查；当前系统安全检查阻塞，不能降级或完成。
- Snapshot: snapshot:tasks/artifacts/permission-guide-file-drag/evidence/582e32adab9fc62d5638de78d34847732b70300469d593e0d1d171a70a6e8403.json#582e32adab9fc62d5638de78d34847732b70300469d593e0d1d171a70a6e8403
- Evidence: 当前自检及未通过结果已记录，保留 Required，待用户处理系统提示后继续验证。
- Task fingerprint: d6a6103fa2d1374b1a0d932bb80761eb79eac67dc46e4a7bc86d87700c1c8f65
