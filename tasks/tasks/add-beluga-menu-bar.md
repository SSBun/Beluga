# 增加 Beluga 菜单栏常驻与主窗口恢复入口

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-08 21:42) |
| Artifacts | [Artifacts](../artifacts/add-beluga-menu-bar/) |
| Kind | Task |

## Scope

用户已确认关闭主窗口后台常驻、菜单栏入口及明确退出。此任务独立于此前的修复/十语言/公开仓库队列；此前要求继续保留，未借本任务解除其阻塞。当前仓库基线已由其他工作更新为 2ae45e6，包、库、数据与辅助程序已统一 Beluga 命名；本任务按该实际基线实施。

## Plan

1. 复用既有状态查询、补全开关和持久化，在专用 status-menu 窗口显示浮动菜单。
2. 点击图标按屏幕工作区定位并聚焦；失焦/ESC收起，设置恢复原主窗口，退出沿用现有清理。
3. 固定查询 SSBun/Beluga 的公开最新发布，区分未发布、当前版本、新版本和失败；类型/构建及实际交互核验后按当前变更重新评估审查。
4. 当前主会话没有原生 subagent 工具；若实际结果需要 R2 独立审查，该能力缺口会阻止最终完成，不能用自检替代。先完成不依赖审查工具的实现与验证。

## Decisions

本轮用户已确认T4，取代最初左键直接恢复主窗口的方案。左/右键图标都显示同一个浮动菜单，状态区快捷开关调用既有set_completion_enabled；仅该命令额外接受受信任的status-menu标签，其他主窗口专用命令不扩大权限。设置/退出/收起及更新检查也限制为status-menu。窗口只获事件监听能力，不给通用文件、网络或Shell权限。

更新来源为此前用户确认的SSBun/Beluga；当前GitHub查询404，返回明确“尚无公开发布版本”，不假报已是最新。版本比较使用项目已有依赖图中的semver。浮窗复用macOS Vibrancy样式参数，不新增UI依赖。

主窗口关闭仍为隐藏，Dock Reopen仍恢复主窗口；原退出socket清理和鲸尾模板保持。此前原生两项菜单的验收只作为历史记录，不能替代当前浮动菜单核验。

## Execution Log

### 001 — 实现与初步检查

已核对安装版本 Tauri 2.12.7 的 tray/menu API、图标18pt原生缩放和 run 退出语义。新增 status_menu 模块与 tray-icon feature，统一左键/菜单/Dock 恢复函数。图标明暗合成已检查，源 PNG 保持。pnpm check、cargo check -p beluga --bins 和新模块 rustfmt 检查通过。完整包构建中，实际 GUI/退出尚待完成。未运行测试。

### 002 — 实际关闭、恢复与退出验证

开发进程93520的原生菜单栏出现鲸尾。实际通过 File→Close Window 两次关闭主窗口，窗口3237的 is_on_screen 由 true 变 false，但进程和 beluga-term --probe 仍正常。第一次左键菜单栏图标恢复窗口，第二次右键菜单选择打开恢复；两次均为原窗口3237，没有副本。右键弹出菜单的原生AX及裁切截图已保存。选择退出后进程消失、broker.sock不存在、probe退出码1。通过Cua启动当前构建包，进程29004存活，包内辅助程序probe退出码0，原生AX可读到菜单栏Beluga入口。源码与包摘要、两轮窗口检查和原图未变均在verified.json。

### 003 — 最终自检与限制

cargo check、pnpm check、pnpm build:app、本地严格签名和git diff --check均通过，未运行单元测试/测试套件。明暗图标合成为预览，不冒充两种系统主题的实测；实际菜单栏截图为本机当前外观。包由后台启动工具启动，未将其首次后台WebView绘制状态作为页面验收；恢复交互的完整检查在同源码开发进程完成。用户显示器布局在包启动后发生变化，停止额外全局鼠标操作，仅核对包内后台探测和原生菜单入口。既有授权后候选交互边界不由本任务解除。

### 004 — 用户修订菜单交互

用户提供 Rex 菜单截图，要求点击 Beluga 状态图标先打开浮动菜单；菜单包含状态区、检查更新、设置及退出，状态区提供自动补全快捷开关。此要求取代此前左键直接打开主窗口的交互。已重新打开原任务，新增 T4；修订后的完整目标尚待用户核对，未开始对应源码修改。旧运行证据仅对应此前原生两项菜单，不作为新浮动菜单的验收证据。

### 005 — 修订目标接受与实现

用户确认T4完整目标。已增加StatusMenu前端、独立受限窗口与动作命令、状态同步事件、基于图标/屏幕工作区的定位、失焦及ESC隐藏。快捷开关复用现有持久化和按键释放路径。更新请求固定公开GitHub API，设置10秒超时，区分404/限流/网络失败和版本比较。pnpm check通过，Rust检查及完整运行核验待完成。

### 006 — 浮动菜单自检与触发修正

类型、Rust检查、完整构建、重新打包和签名均通过。实际菜单开关关闭后，设置文件与主窗口同步暂停；主窗口恢复开启后浮窗同步，最终恢复原开关值。真实更新检查返回暂无公开发布。设置/退出通过调试器触发实际DOM按钮处理器，分别恢复原主窗口、结束进程并清理socket。收紧尺寸为320×240并跨工作区显示后，实际Esc及原生焦点切换隐藏核验通过；主窗口/候选窗口对新增命令的越界调用均被拒绝。

左键释放事件在当前驱动路径未稳定触发，改为按下时打开。最新包进程26045实际左键点击后显示窗口4452，500ms后仍可见；原生Esc后隐藏。更新、持久化、同步、设置和退出处理器未在已有运行检查后改变。全部版本、方法与限制详见 evidence/popover-verification.md；当前图为popover-current.png。未运行测试套件；新发布/最新版本分支未在线实测，不宣称覆盖所有显示器组合。当前无原生subagent工具，R2独立审查不能执行，保存实现和自检后阻塞而不降级。

### 007 — 后续外观修正

用户要求移除半透明外沿，已由独立局部外观任务 [fix-status-menu-clear-edge](fix-status-menu-clear-edge.md) 修改一条CSS规则及原生shadow布尔值，并重新构建、签名、启动核验。本任务的R2 Required和Blocked不变；此前源码/包快照已过时，恢复审查前必须采纳最新内容、刷新对应自检和快照，不能复用旧摘要作为当前构建身份。

### 008 — 原生无箭头面板修订

用户后续明确要求原生玻璃质感、无箭头及13pt紧凑内容，执行记录为 [native-status-menu-popover](native-status-menu-popover.md)。当前实现已用NSPanel/NSVisualEffectView取代普通Tauri浮窗，保留React和原控制命令。原R2审查义务不变；原任务的旧快照、旧外观和焦点证据不能代表当前实现，恢复时需采用该修订并重新核对。

## Task Summary

**浮动状态菜单**：[src](../../src/) 新增StatusMenu入口、真实补全状态与快捷开关、更新结果反馈、设置及退出操作，复用现有视觉参数和开关样式。

**托盘与受限控制**：[src-tauri](../../src-tauri/) 复用同一状态窗口，按图标/工作区定位并在按下时打开，失焦/ESC收起；只为受信任状态窗口开放必要动作和补全控制，事件同步两个界面，固定GitHub发布查询并区分错误。

**模板与说明**：[图标资源](../../src-tauri/icons/)、[README](../../README.md) 和[品牌文档](../../assets/branding/README.md) 保留鲸尾模板并同步新菜单用法；原始品牌图不变。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用已有补全控制、状态通知、窗口和样式；不新增更新安装器或通用权限。 | 两个窗口保留各自的小型状态读取逻辑，避免无关主窗口重构。 |
| Stability | A | 原生点击/Esc、开关与主窗口同步、实际404反馈、设置退出处理链、失焦及窗口标签拒绝检查均有证据；见popover-verification.md的版本和方法区分。 | 未覆盖所有显示器组合；新发布响应分支仅静态检查，独立审查尚未执行。 |
| Completeness | B | 浮动菜单实现与运行自检已交付，当前截图及源/包摘要已保存。 | 缺少R2所需的原生独立Reviewer能力，任务不能进入完成状态。 |

## Block

Reason: T4 实现与当前运行自检已保存。本轮涉及新增可信窗口对补全持久化的控制、跨窗口状态同步、焦点/多屏定位和外部发布查询，需 R2 独立只读审查。当前主会话工具表没有 subagent 或 subagents_enable，无法发起原生 fresh Reviewer；没有执行或通过本轮独立审查，不能沿用此前 R1 豁免。

Unblock when: 恢复原生 subagent 工具，能够以 fresh context 和真实只读工具限制启动 Reviewer；先核对当前源/包/证据快照及实际运行状态，漂移则刷新自检与评估，再用 csl_review_config 返回的精确 launch.model 派发审查并处理反馈。用户对 T4 的接受保持有效，不需重复确认目标。

## Target
- [x] T1: 关闭主窗口仅隐藏窗口，后台终端服务继续运行。
- [x] T2: macOS 菜单栏显示 Beluga 图标，浮动菜单中提供恢复并聚焦主窗口及明确退出入口，点击交互按 T4 修订。
- [x] T3: 退出正常停止应用，窗口恢复不创建重复窗口，保留既有终端、权限与设置行为。
- [x] T4: 点击状态栏图标打开包含真实补全状态与快捷开关、检查更新、设置和退出项的浮动菜单；开关与主窗口同步，设置恢复主窗口，退出结束后台服务。此交互取代 T2 中的点击图标直接打开主窗口。

## Result

- T1: 主窗口CloseRequested仍仅隐藏；本轮popover-main-closed.json确认隐藏，旧关闭后broker探测记录保留；当前包probe0，详见popover-verification.md。
- T2: 本轮交互按T4替换：popover-current.png显示状态/开关/检查更新/设置/退出；实际设置按钮处理链恢复原主窗口，见popover-settings-restored-dom.json及方法说明。
- T3: 浮窗实际退出按钮经React/IPC结束进程并清理socket，见popover-quit.json；命令/退出处理器在后续几何和Down触发修正中未改变，当前包重启probe0。
- T4: 当前包进程26045原生左键按下打开窗口4452，320x240，见popover-down-left-open.json与popover-current.png；当前Esc隐藏通过。开关/主窗口同步、真实404更新反馈、设置退出、原生失焦与命令标签拒绝证据及版本边界详见popover-verification.md。独立审查未执行，未标记最终完成。
- Review gate: Required — 本轮R2；原生fresh只读Reviewer工具当前未暴露，主会话自检不能替代。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Stale
- Reason: 新增可信窗口补全控制权限及持久化状态同步，并协调浮窗焦点、多屏与外部发布查询，需独立核对控制边界和交互遗漏。
- Snapshot: snapshot:tasks/artifacts/add-beluga-menu-bar/evidence/eba199bec5ea77b38c3683df343e2eb36ccc81e51aa19ddb251655a7715af5f0.json#eba199bec5ea77b38c3683df343e2eb36ccc81e51aa19ddb251655a7715af5f0
- Evidence: 当前Result、Self Assessment、popover-verification.md与popover-verified.json；运行与编程触发方法分列，未运行测试。
- Task fingerprint: 75cf370ce1d5c418e0a9c3d874dc1468bbf10b6479e65b32196d85ddce6d83f5
