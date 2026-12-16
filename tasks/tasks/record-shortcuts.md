# 录制和禁用终端快捷键

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 21:15) |
| Artifacts | [Artifacts](../artifacts/record-shortcuts/) |
| Kind | Task |

## Plan

1. 支持录制、重录、关闭、取消、冲突提示和恢复默认。
2. 同步原生校验与终端绑定，验证多语言和真实键序列。

## Execution Log

采用终端可识别的 Ctrl 字母、Ctrl+X 后接字母与 F5–F12，保留旧配置。三语言模拟录制和六组独立 HOME 的真实 zsh PTY 验证通过。

## Task Summary

替换预设下拉框，支持单项禁用和重新录制启用。保留新终端生效机制及自定义 zsh 绑定优先规则。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用 Shortcuts、保存接口和 ZLE | 按键映射分层维护 |
| Stability | B | 六组 PTY 验证、拒绝冲突 | 终端需透传按键 |
| Completeness | A | jsdom 三语言交互、十种语言检查 | 未测安装版物理键盘 |

## Target
- [x] T1: 三个动作可录制、取消、禁用、恢复，校验冲突并兼容旧配置。
- [x] T2: 验证录制界面和真实终端按键。

## Result

- T2: 离线 Rust 构建、pnpm build/check、zsh 语法、diff 检查通过。隔离 PTY 默认、旧 G、功能键 F5/F12、Ctrl+K 与 Xb 和 Ctrl+L、禁用、插件保护六组通过。
- T1: 改用 event.key。英德法中 jsdom 模拟 IPC 均验证冲突、保留键拒绝、取消、禁用、重录、恢复。key=a/code=KeyQ 录为 A，key=y/code=KeyZ 录为 Xy。十种语言 315 条，构建通过。
- Review gate: Passed — TR-1 已用 event.key 并验证 Xy 与 A。TR-2 宿主 SHA256 逐文件复验 16/16 与清单通过，独立复核无阻塞。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 录制与终端输入路由复核
- Snapshot: snapshot:tasks/artifacts/record-shortcuts/evidence/8e8eb24f79335fab4f7f006fba464b89f41fe1e420bc2a41cc51ba94e62c06c1.json#8e8eb24f79335fab4f7f006fba464b89f41fe1e420bc2a41cc51ba94e62c06c1
- Evidence: T1 德法布局与 T2 PTY
- Task fingerprint: 5ff44d04672504a7dc482ab33e7653d0c84e01aa6ffe6e64ef6c7fe6aa255e9b
## Review Reports

- Schema: task-review-reports/v1

| Round | Report | Snapshot | Outcome | SHA256 |
| --- | --- | --- | --- | --- |
| 01 | [Round 01](../artifacts/record-shortcuts/reviews/round-01.md) | snapshot:tasks/artifacts/record-shortcuts/evidence/f78945ea8e91fb369dce48eff749416bdc2e1a89482c722ac74b90d6d164ee23.json#f78945ea8e91fb369dce48eff749416bdc2e1a89482c722ac74b90d6d164ee23 | findings | df40c79372ae61158c15d8f3dc943c706a09883ee2dfb48dde55245fc1f314f2 |
| 02 | [Round 02](../artifacts/record-shortcuts/reviews/round-02.md) | snapshot:tasks/artifacts/record-shortcuts/evidence/8e8eb24f79335fab4f7f006fba464b89f41fe1e420bc2a41cc51ba94e62c06c1.json#8e8eb24f79335fab4f7f006fba464b89f41fe1e420bc2a41cc51ba94e62c06c1 | no blocking findings | 4bde0fc6117837e9ed7958f594ac3c68685a7c060b967604065891867044c9ab |
| 03 | [Round 03](../artifacts/record-shortcuts/reviews/round-03.md) | snapshot:tasks/artifacts/record-shortcuts/evidence/8e8eb24f79335fab4f7f006fba464b89f41fe1e420bc2a41cc51ba94e62c06c1.json#8e8eb24f79335fab4f7f006fba464b89f41fe1e420bc2a41cc51ba94e62c06c1 | incomplete | 2821a5ae74c54485222d0e67067232fef711ac381089d8db410763c8221be433 |
| 04 | [Round 04](../artifacts/record-shortcuts/reviews/round-04.md) | snapshot:tasks/artifacts/record-shortcuts/evidence/8e8eb24f79335fab4f7f006fba464b89f41fe1e420bc2a41cc51ba94e62c06c1.json#8e8eb24f79335fab4f7f006fba464b89f41fe1e420bc2a41cc51ba94e62c06c1 | no blocking findings | 54161d84c995b14f3dcbd406083ff439525b18e828aad5a6d50ca6a004172f10 |

## Verification

- Passed: 六组 PTY、四语言模拟键位、构建、快照与复审通过。
