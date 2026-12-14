# 在终端设置显示各连接会话的状态

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 17:19) |
| Kind | Task |
| Parent | beluga-smart-completion |

## Plan

复用设置页会话快照和国际化文案。

## Execution Log

- app_status 提供会话快照，界面监听变化并每 1.5 秒刷新。使用短编号区分同目录会话。

## Task Summary

终端页增加按编号排列的连接列表，展示目录和运行状态，不改代理。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 复用 Row 和状态 | 无新数据源 |
| Stability | A | 类型检查通过，只读渲染 | 未实机观察 |
| Completeness | A | 已核对字段及刷新路径 | 列表仅含当前连接 |

## Target
- [x] T1: 按连接显示终端、目录和运行状态，随会话更新。

## Result

- T1: App.tsx 按 id 显示终端、目录和运行状态，沿用事件和轮询刷新。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 只读展示已有字段
- Snapshot: d7e12dbb38e927f42c922f153db4a875641329e4
- Evidence: app_status 和 App.tsx 字段对应，pnpm check 通过
- Result clarity: 终端页会话列表
- Bounded impact: 仅渲染
- Low risk: 未修改连接或写入逻辑
- Sufficient verification: 类型检查与字段核对
- Task fingerprint: e75a69ca2ab88f29ee7993632b8725074eae6bc9bbd549b581920625987bb0f0

## Verification

- Passed: git diff --check 和 pnpm check 通过，未运行测试。
