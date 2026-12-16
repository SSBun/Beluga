# 快捷键设置与命令面板单次组合键

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 19:44) |
| Artifacts | [Artifacts](../artifacts/terminal-shortcuts/) |
| Kind | Task |

## Plan

1. 集中管理三种 zsh 快捷键，迁移已有历史设置并校验重复。
2. 新增独立设置页及十种语言，终端按新设置绑定和提示。
3. 用隔离会话和模拟设置界面核对行为。

## Execution Log

默认 Ctrl+G 取代标准 send-break。旧历史占用 G 时保留面板 Xk。独立保存保留历史参数。同步更新使用说明和面板基准入口。首次观察临时目录清理遇到终端退出竞争，等待退出后重新观察五组均通过。

## Task Summary

三个动作可选择 G、R、O、T、Xk、Xn 或关闭，支持恢复默认。新终端生效。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用设置持久化、共用 Rust 解析 | 预设选项 |
| Stability | B | 五组真实 PTY，保留自定义控件 | 未覆盖所有终端插件 |
| Completeness | A | 十种语言校验，中德英模拟交互 | 未验证真实窗口写入到终端全流程 |

## Target
- [x] T1: 设置页独立管理面板、历史和预测快捷键，保留历史选择并支持禁用与恢复。
- [x] T2: 验证终端快捷键、冲突和多语言设置。

## Result

- T1: 独立页面三项可调整、关闭和恢复。中德英 jsdom 模拟 IPC 校验占用禁选、保存与恢复；Rust 共同校验和兼容历史 G。
- T2: 离线 Rust 构建、pnpm build、pnpm check 309 条十语言、zsh 语法、diff 检查通过。临时 HOME 真实 PTY 默认、旧 G、改键、禁用和自定义控件五组通过。改键后 Ctrl+G 插入 echo bravo，光标 10。
- Review gate: Skipped — [no-subagent] 宿主没有独立只读子代理调度工具
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 终端输入和持久化快捷键
- Snapshot: snapshot:tasks/artifacts/terminal-shortcuts/evidence/8555d4f2663199854c2710cc77edd1ee83ea208533f82de057c16f1d7dcc2225.json#8555d4f2663199854c2710cc77edd1ee83ea208533f82de057c16f1d7dcc2225
- Evidence: T1 设置和 T2 PTY
- Task fingerprint: f94cabb599748335a97c3c741869a5e013630b4c57d4cac9905c79990a2e47a8

## Verification

- Passed: 五组隔离 PTY、三语言模拟交互、前后端构建检查通过。
