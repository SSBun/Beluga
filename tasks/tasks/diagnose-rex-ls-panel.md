# 排查 Rex 中 ls 补全面板未显示

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 14:27) |
| Kind | Task |

## Plan

- 核对截图对应的 Rex 窗格、辅助进程和服务连接。

## Execution Log

- 001: 当前工作区 804d0d2 加菜单修复。Rex 窗格 01a26b28 的末行匹配 ls；对应 helper 10952 启动于 12 月 13 日 00:49，lsof 显示连接 ->(none)。当前服务 7792 启动于 12 月 14 日 14:25:23，截图文件时间 14:25:45。doctor 确认辅助功能授权，配置启用补全。读取 beluga-term.rs 和 app.rs 确认断线关闭且不重连，服务需要会话事件。

## Task Summary

- 已定位该旧窗格连接断开。未改应用或终端，未运行测试。无法回溯断开时刻。

## Self Assessment

- R0。直接比对 Rex 末行、进程环境标识、服务及套接字和源码，未将服务可用推断为会话正常。

## Target
- [x] T1: 核实运行版权限、会话和显示条件，说明截图场景的证据和未确定项。

## Result

- T1: Rex 末行 ls 对应 PID 10952，连接无对端；服务 7792 正常且授权，旧会话无重连路径。无法确定最初断开时刻。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R0
- State: Current
- Reason: 只读诊断
- Snapshot: 804d0d2 加当前菜单修复，服务 7792 和终端 10952
- Evidence: Execution Log 001
- Task fingerprint: 4e8335c12de3857ed8b419dddc5c9fdacf20a528cb52164ad11a0b402d24628c

## Verification

- Passed: 按窗格复核末行 ls，lsof 再次显示无对端，beluga status 正常。
