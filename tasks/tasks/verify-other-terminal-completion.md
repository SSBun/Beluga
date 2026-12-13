# 实测 Terminal.app、iTerm2 和 Ghostty 补全

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-13 10:36) |
| Kind | Task |

## Scope

在正在运行的 Rex 修复版上验证另外三个受支持的 macOS 终端。测试使用专用新窗口和本地 zsh，交付逐项结果。

## Plan

核对运行版本、接入和权限，在 Terminal.app、iTerm2、Ghostty 内重复输入相同的候选前缀，并记录显示和清空结果。

## Execution Log

### 001 — 版本与回归测试

固定当前 Beluga 0.3.0 开发进程 70755，`beluga doctor` 确认服务、辅助程序、脚本和辅助功能权限正常。Terminal.app 2.15 的本地 zsh 自报 `Apple_Terminal`、`BELUGA_ACTIVE=1`，iTerm2 3.7.9 的专用窗口由当前 `beluga-term` 启动 zsh。确认对应测试窗口处于前台后，分别输入 `git che` 和 `ls -a` 各三次。每次清空使旧面板隐藏，再输入触发新面板，两款终端均为 6/6。实际候选窗口截图显示 `checkout` 和 `-a, --all`。

### 002 — Ghostty 对照与复测

第一轮使用了一个以 `--config-default-files=false` 启动的既有 Ghostty 实例。该实例中新建的专用窗口直接运行 zsh，进程树没有 `beluga-term`，六次均无面板。随后单独启动使用正常配置的 Ghostty 1.4.0 并打开专用窗口。当前 `beluga-term` 是该窗口 Shell 的父进程。第一轮 `git che` 两次显示、一次在观察期内未显示，`ls -a` 三次显示。第二轮两种输入各三次均显示。正常配置合计 11/12，漏掉一次的原因未确定。清理专用窗口后复核服务和版本摘要无变化。

### 003 — 辅助探针判读

独立 Swift 探针在三种终端前台时也读到系统范围 `AXFocusedUIElement` 错误 -25204，而实际 Beluga 通过这三种终端的候选显示路径。该探针结果只能描述探针进程的观测。之前的 Rex 修改前后显示对照仍成立，独立探针本身不足以证明修复前的 Beluga 进程在同一调用处退出。

## Task Summary

本次交付三个终端的原生回归结果，没有产品源码或配置变更。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | S | 复用同一运行版本和两条前缀，直接观察终端输入与候选窗口。 | 范围限当前本地 zsh 和候选显示。 |
| 稳定性 | A | 实际连接、焦点、清空、终端内容和 WindowServer 面板结果已对照。Ghostty 实例差异已核查。 | 正常配置的 Ghostty 有一次超出观察期，根因未确定。 |
| 完整性 | S | 三个终端均有实际结果，Ghostty 的配置差异与复测次数已注明。 | 未测试候选写回或运行项目测试套件。 |

## Target
- [x] T1: 在当前 Beluga 修复版中逐一核验 Terminal.app、iTerm2 和 Ghostty 的本地 zsh 接入及实际补全面板显示，报告每个终端的原生观察和限制。

## Result

- T1: Beluga 0.3.0 开发进程 70755，在前台本地 zsh 专用窗口输入 git che 和 ls -a。Terminal.app 2.15 为 6/6，iTerm2 3.7.9 为 6/6，Ghostty 1.4.0 正常配置为 11/12，其中第二轮 6/6。Ghostty 另一个未接入的定制实例为 0/6。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R0
- State: Current
- Reason: 本次请求只核验和汇报当前运行版，无交付物源码或配置变更。
- Snapshot: 运行二进制 SHA-256 f6fb66ae19628cd74a4dd2702addd5fe3d63e62e124564a9f4b7288984be2d59；platform.rs SHA-256 ab0950d0affb40a574dbba38dd2f5a6111bade8247e6ee0921f08fe872bc6115
- Evidence: 执行记录 001–003，三个终端可见窗口与两条前缀，Shell 进程树与实际候选截图。
- Task fingerprint: 95ca7f8b7d39220c5a0809ead2b136f59778dcf5a72a94ae6d0faea8fcbc72f2

## Verification

- Passed: 清理核验窗口后确认仍是进程 70755，代码和运行二进制 SHA-256 与测试前一致，beluga doctor 与 git diff --check 通过。
