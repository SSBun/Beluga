# 定位 Rex 新终端启动报错

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-08 22:01) |
| Kind | Task |

## Target
- [x] T1: 解释截图中的 zsh 报错，查明新 Rex 会话调用的启动脚本、可执行文件及其终止原因，并给出适用的恢复方法。

## Scope

只读诊断用户截图中的 Rex 启动报错，核对本机 Shell 配置、相关产物及系统日志。

## Execution Log

### 001 — 对齐实际启动和系统终止记录

截图显示 21:57:41 的新会话尝试执行旧调试辅助程序 `target/debug/bin/fig-verge-term --probe`。`.zshenv` 的第 1–3 行是新版 Beluga 区块，第 4–6 行仍加载旧版生成脚本。旧脚本为 `TERM_PROGRAM=rex` 启用旧辅助程序，且以 `-S` 判断旧 socket 是否存在。旧 socket 文件仍存在，实际连接返回 `ECONNREFUSED`。在 21:57:41 与 21:57:52，内核记录 `load code signature error 2` 和 AppleSystemPolicy 拒绝相同路径，崩溃报告显示父进程 zsh，终止为 `SIGKILL (Code Signature Invalid)`，分类 `CODESIGNING / Taskgated Invalid Signature`。直接调用同一文件的 `--probe` 再现退出 `-9` 和相同系统分类。旧文件的磁盘严格验签通过，系统执行阶段仍拒绝；未查明两者差异的底层原因。新版 Beluga broker 随应用启动出现并能连接。

### 002 — 核对新版入口和恢复范围

运行进程路径为当前本地 `Beluga.app`，应用包 bundle ID 为 `com.ssbun.beluga`。包内 `beluga-term --probe` 在 broker 就绪后退出码为 0，应用包严格验签通过，现有新版集成已启用 Rex。新版辅助程序的子 zsh 通过 `BELUGA_ACTIVE` 避免递归，并继续加载用户 `.zshenv`。旧区块检查 `FIG_VERGE_ACTIVE`，因此新版应用启动后仍可能尝试执行旧探测。修复建议是备份 `.zshenv` 后仅移除旧管理区块，保留新版管理区块和数据原件，再打开新的 Rex 会话。本次只读定位，未执行配置修复或项目测试套件。

## Task Summary

本次交付本机诊断结论与恢复方法。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | S | 直接核对实际注册的启动区块、失败的二进制和同一时间的系统记录。 | 查询范围限本机 Rex 报错。 |
| 稳定性 | A | 终端记录、系统崩溃分类、原命令和当前新版探测一致。 | 尚未定位旧二进制磁盘验签与系统执行结果不一致的更底层原因。 |
| 完整性 | S | 已覆盖命令调用来源、报错含义、新版启用状态和最小恢复范围。 | 仅验证当前运行状况，配置修复后的会话不在本次验收范围。 |

## Result

- T1: 用户截图所示 21:57:41 的 zsh 从 .zshenv 旧管理区块调用旧辅助程序，macOS 崩溃报告、内核日志和直接探测均证实执行时按签名终止；新 Beluga 探测退出 0，最小恢复是备份后仅移除旧管理区块。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R0
- State: Current
- Reason: 只读本机诊断，交付为会话结论，只有任务记录发生变更。
- Snapshot: 本机 21:57:41 与 21:57:52 的诊断报告及同路径复现；Beluga HEAD 2ae45e6，当前运行应用 bundle ID com.ssbun.beluga。
- Evidence: 任务 Execution Log 001–002 中的启动脚本、系统终止分类和当前辅助程序退出码。
- Task fingerprint: 95267348c6021ab758377e1e5c17b8d3946a73f85177e174f55daecfbf4e515f

## Verification

- Passed: 回查 .zshenv 调用顺序、旧脚本变量及当前包内辅助程序，确认新版 broker 就绪后退出 0；配置修复未执行。
