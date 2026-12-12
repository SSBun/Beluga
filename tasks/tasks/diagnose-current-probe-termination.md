# 定位当前调试辅助程序启动被终止

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-12 12:53) |
| Kind | Task |

## Scope

只读定位用户截图中的 Shell 启动故障，不修改用户启动配置或签名。

## Execution Log

### 001 — 实际启动路径与系统终止分类

用户截图中的12:50:34启动调用 target/debug/bin/beluga-term --probe。当前 .zshenv 加载 Application Support/Beluga/shell/launch.zsh，该生成脚本确实将 probe 和 exec 都绑定到该路径。对应 beluga-term-2026-12-12-125034.ips 报告的异常为 SIGKILL (Code Signature Invalid)，termination namespace CODESIGNING、indicator Taskgated Invalid Signature。该报告父进程为 zsh，责任进程为 ghostty。

### 002 — 同场景复现与不同产物比较

用 Python subprocess 对实际 --probe 入口逐一调用：target/debug/bin/beluga-term 返回 -9；Cargo 直接产物 target/debug/beluga-term 及应用包 Contents/Resources/bin/beluga-term 均返回0。失败文件磁盘 codesign --verify --strict 仍通过，属于执行阶段系统拒绝；未证实签名缓存或更底层拒绝机制。三份文件签名标识不同。当前 app.rs terminal_binary 优先选择 resource_dir/bin/beluga-term，仅当不存在才选择主程序同目录的 beluga-term，因此 dev/bin 副本存在时不会走到已验证可执行的直接产物。

### 003 — 修复建议与边界

建议后续修复将开发运行时的辅助程序解析优先指向当前 Cargo 直接产物，应用包运行继续使用 Resources/bin，再通过现有 refresh_application_path 更新已管理的启动脚本，避免只改一次用户 Shell 路径。需要在修复中核对开发/打包两个入口及新终端 probe。当前仅完成诊断，未修改配置、二进制签名或产品源码，未运行项目测试。

## Task Summary

本次仅交付启动故障的原因与处理建议，没有产品或用户配置修改。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 聚焦实际Shell脚本、三份helper及匹配时间的系统报告。 | 不进行全局签名环境审计。 |
| Stability | A | 同一--probe路径复现-9，系统报告确认签名终止，另两份产物返回0。 | 磁盘验签通过与执行拒绝之间的底层原因仍未知，不能声称签名缓存已证实。 |
| Completeness | S | 已说明直接原因、选择该路径的机制与开发/打包分支修复建议。 | 未执行修复；后续仍需更新管理脚本并验证新会话。 |

## Target
- [x] T1: 根据实际Shell入口、辅助程序状态与系统终止证据，定位截图中beluga-term --probe被终止的原因并给出处理建议。

## Result

- T1: 现有生成Shell脚本调用dev/bin副本；12:50:34系统报告确认SIGKILL Code Signature Invalid，直接probe复现-9，Cargo直接产物及包内产物均返回0；已追踪资源副本优先的选择逻辑并给出开发/打包分支处理建议。底层执行拒绝机制未知，未执行修复。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R0
- State: Current
- Reason: 只读本机诊断，仅任务记录发生修改。
- Snapshot: 2026-12-12当前launch.zsh、app.rs terminal_binary、同时间ips及三份helper的直接probe观测。
- Evidence: Execution Log 001–003；beluga-term-2026-12-12-125034.ips签名终止分类。
- Task fingerprint: 73a91baf3c077c0c9328ade1853ac032117b4ea22e86180f41418aca109ea3a5

## Verification

- Passed: 实际启动脚本、路径选择、系统报告与同入口probe结果一致；磁盘验签与执行阶段拒绝明确区分，未修改产品或用户配置，未运行测试套件。
