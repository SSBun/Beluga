# 排查新建或切换终端会话后候选显示延迟

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 17:07) |
| Kind | Task |

## Execution Log

- 001: 当前 1ec3003 含本地自动重连改动。doctor 正常。使用隔离 HOME 开发实例 70248 与两个临时 Rex 标签，记录辅助进程消息并轮询窗口。首个标签 ls 加空格可见，第二个 cd 加空格无 focus true，观察两秒未显示。切回第二个标签收到 focus true，两秒未显示，追加 L 后可见。再回第一个标签，两秒未显示，追加减号后可见。临时标签及实例已清理。
- 002: app.rs 208、664 行要求多会话显式焦点。245、689 行按已有 restored 回放。parser/hooks.ts 67 行及 state/index.ts 359 行在未标记恢复且输入大幅变化时隐藏到下一次按键。未直接读取前端内部状态。

## Task Summary

分别定位新会话缺少焦点和已有会话切换触发隐藏的条件。只读诊断，未修改产品或运行项目测试。

## Self Assessment

- 简洁性 A、稳定性 A、完整性 A。隔离复现和源码互证，未把轮询时间当作渲染延迟测量。

## Target
- [x] T1: 分别核查 Rex 新建及切换会话时补全触发和可见性，说明原因和证据边界。

## Result

- T1: 两标签复现新建未报告焦点、切换后需再输入才显示的现象，源码对应条件见执行记录 002。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R0
- State: Current
- Reason: 只读诊断
- Snapshot: 1ec3003 加本地重连改动，开发实例 70248
- Evidence: Execution Log 001–002
- Task fingerprint: 76a76df28433f80f2e53a91ef72639792ce89613b90babfac4fd0e18bb98e105

## Verification

- Passed: 已核对消息、窗口和两条源码路径，临时标签已清理。
