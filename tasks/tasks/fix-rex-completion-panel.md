# 修复 Rex 中 Beluga 补全面板不出现

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-13 01:03) |
| Artifacts | [Artifacts](../artifacts/fix-rex-completion-panel/) |
| Kind | Task |

## Scope

复现并修复本机 Rex 的 Beluga 补全面板显示问题，保留现有辅助功能授权与终端输入保护。

## Plan

1. 验证本机服务、Rex 接入、焦点和候选面板显示链路，定位可复现的断点。
2. 已修复并在实际 Rex 会话中完成前后对照。当前候选已满足显示验收，待独立只读审查。

## Decisions

用户确认完整目标。核验使用单独创建的 Rex 标签页，现有用户会话仅做状态检查。

## Execution Log

### 001 — 核对实际接入和启用状态

当前 Beluga 0.3.0 开发进程的服务、启动脚本和实际辅助功能授权均通过 `beluga doctor`，补全已开启。Rex 1.0.1-preview.2 的专用新标签页回读 `TERM_PROGRAM=rex` 和 `BELUGA_ACTIVE=1`，外层终端已启用 1004 焦点报告模式。

### 002 — 复现并定位焦点查询断点

现象已在已接入的 Rex 本地 zsh 专用标签页中复现三轮。每次未提交地输入 `git che`，WindowServer 均未报告任何 Beluga 可见窗口。Rex 处于前台且辅助功能进程已获授权时，系统范围 `AXFocusedUIElement` 每次无结果，同一进程的应用范围查询每次返回当前 `AXTextArea` 且可以读到光标矩形。现有 `caret_for` 仅查询系统范围，即使候选已生成，也会在显示、拦截或写回前因缺少终端定位而提前退出。应用范围查询能恢复当前受检焦点入口，尚待修改后验证候选完整链路。

### 003 — 修复和原生验收

修复版按 Rex 的前台进程 PID 查询应用范围焦点，保留辅助功能授权、进程路径、文本区域与现有会话保护。当前开发实例已由原有 Tauri 监视流程重建并运行，`beluga doctor` 确认服务与授权正常。Rex 专用新标签页确认 `TERM_PROGRAM=rex` 和 `BELUGA_ACTIVE=1`。未提交地输入 `git che` 三次，三次都观察到正常尺寸候选窗口。按截图输入 `ls -a` 三次，每次先清空并确认候选已隐藏，随后均观察到正常尺寸候选窗口。原生候选窗口截图显示 `-a, --all` 及说明。已清理本次创建的核验标签页。`cargo check --locked -p beluga --bin Beluga` 与 `git diff --check` 通过。未运行测试套件，未验收其他终端或候选写回。

## Task Summary

**macOS 终端补全** [src-tauri/src](../../src-tauri/src/) 将 Rex 的光标定位接到其前台进程的应用范围焦点查询，并验证返回元素与前台终端进程一致。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | S | 单个原生模块复用现有 AX 查询和光标定位路径，只为 Rex 选择应用范围焦点。 | 范围限本次已证实的焦点问题。 |
| 稳定性 | A | 实际开发进程授权、两个补全输入、清空后关闭及重显都经过核对。编译与差异检查通过。 | 未实测其余终端、候选写回或长时间运行。 |
| 完整性 | S | 复现、焦点断点与真实候选窗口证据覆盖 T1/T2。 | 未运行项目测试套件。 |

## Block

- Reason: 原生显示验收已通过。本次 AX 焦点变更也在键盘拦截和补全写回守卫路径上，需独立复核。当前 Pi 会话未提供可启动全新上下文、且由宿主强制只读的 Reviewer 工具。
- Unblock when: 可由宿主启动具备只读权限、可访问快照的独立 Reviewer，完成对当前源码和观测的审查与发现闭环。

## Target
- [x] T1: 在 Rex 的本地 zsh 会话中复现面板不出现的问题，定位实际触发条件。
- [x] T2: 在已启用 Beluga 补全并满足现有权限要求的 Rex 本地 zsh 会话中，输入有匹配候选的命令时，补全面板能在重复尝试中稳定出现。

## Result

- T1: 修复前 Beluga 开发进程 7234，Rex GUI 1.0.1-preview.2，本地已接入 zsh。前台输入 git che 三轮未显示；系统范围 AXFocusedUIElement 无结果，同一 PID 的应用范围 AXTextArea 连续返回有效矩形。见执行记录 001–002。
- T2: 修复后进程 70755，二进制 SHA-256 f6fb66ae19628cd74a4dd2702addd5fe3d63e62e124564a9f4b7288984be2d59。权限有效的新接入 Rex 本地 zsh 中，git che 与 ls -a 各三轮都出现候选窗口。ls -a 三轮清空后均隐藏并再次弹出，候选内容见 evidence/rex-ls-options.png。
- Review gate: Required — 当前会话无可启动的独立只读 Reviewer，保持待审查。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 改变原生 AX 焦点来源及前台进程匹配，同一定位条件同时决定何时显示候选、拦截按键和允许写回，需独立核对焦点切换及输入边界。
- Snapshot: snapshot:tasks/artifacts/fix-rex-completion-panel/evidence/f5b2eb5b6a99f11c6fbe8e4939d7451c8446715948040c37566bc35ae997d7b5.json#f5b2eb5b6a99f11c6fbe8e4939d7451c8446715948040c37566bc35ae997d7b5
- Evidence: 执行记录 001–003、T1/T2、Rex 原生候选截图及 Rust 编译检查。
- Task fingerprint: ff914e92a85b23d6f74f1aa745f394c73b0187d7c70ebdddecaaa5d8722a6716
