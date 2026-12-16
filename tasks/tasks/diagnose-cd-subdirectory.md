# 排查 Rex 在 Beluga 子目录中 cd 候选未显示

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 15:42) |
| Kind | Task |

## Plan

核对真实连接和目录，隔离复现灰色历史建议，跟踪前端判断。

## Execution Log

- 001: Rex 目标窗格末行 cd 后 src/ 使用索引色 8，zsh 加载 zsh-autosuggestions，默认 fg=8。52429 与 41717 的 socket 对端匹配，doctor 正常。src 目录含 assets、locales。
- 002: 同一开发版代理、同一目录、两个隔离 zsh 逐字输入 cd 和空格，未加载插件返回 (cd 加空格,3)，加载插件并预置 cd src/ 历史后返回 (cd src/,3)。前端 state/index.ts 在光标对应 s 时触发单词中间保护。未直接获取原窗格当时消息。

## Task Summary

只读定位灰色历史建议混入输入，未修改产品，未运行测试套件。

## Self Assessment

- 简洁性 A、稳定性 A、完整性 A。真实连接与隔离对照互证，保留截图时刻的证据边界。

## Target
- [x] T1: 对照截图核查会话、输入和目录候选路径，说明可确认的原因和限制。

## Result

- T1: 连接正常，灰色建议进入缓冲区，光标 3 处对应 s，触发前端保护。隔离复现未直接截获原窗格消息。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R0
- State: Current
- Reason: 只读调查
- Snapshot: 804d0d2 加本地重连改动，14:47:11 构建的辅助进程
- Evidence: Execution Log 001–002
- Task fingerprint: 77950c338db8650e6a19f1d829f5ab97e9347d67491966f0e5f6263c649b5147

## Verification

- Passed: 实际目录与两组隔离会话消息、前端判断交叉核对。
