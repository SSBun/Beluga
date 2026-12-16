# Beluga 重启后自动恢复已有终端的补全连接

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-14 14:49) |
| Artifacts | [Artifacts](../artifacts/reconnect-terminal-sessions/) |
| Kind | Task |

## Scope

用户确认仅处理新版终端代理断线后的恢复。旧进程需首次新开会话。保留用户现有终端、设置和此前状态菜单改动。

## Plan

1. 保留离线 zsh 标记和 PTY 解析，在独立读线程重连，恢复最新状态并隔离过期按键。
2. 校验候选订阅时序、恢复输入识别和前后台焦点，用隔离 PTY 与实际 Rex 观察结果。
3. 完成构建检查与独立审查。当前会话无独立只读子 Agent 派发工具。

## Execution Log

- 001: 旧版断线会永久移除 zsh 钩子，停止模型更新并分离输入路由。新版在 250 毫秒至 3 秒之间退避，保留原 Shell，仅缓存最新提示符或运行状态。焦点失去和断线撤销拦截，按键带连接代次校验。
- 002: 隔离 Rex 观察到重连消息到达但候选未出现。将 candidate_ready 移至输入订阅成功后，使用 restored 标识让恢复内容避开大段粘贴的隐藏逻辑。保留普通粘贴和焦点限制。
- 003: 两个临时真实 zsh PTY 断线期间执行命令均返回 READY:42。在断线期切换焦点与目录，两次恢复的会话标识、输入和工作目录一致。向两个会话分别发送匹配的插入请求，仅聚焦会话收到 z。证据见 [final-pty](../artifacts/reconnect-terminal-sessions/evidence/final-pty)。
- 004: 新建临时 Rex 标签页，用隔离 HOME 的实际 Beluga 开发实例及本地转发记录器，输入 ls，关闭该独立实例，离线追加空格后重启。切回 Rex 后 WindowServer 确认 14264 为 326×146 的第 5 层可见窗口，继续输入减号仍可见。无焦点报告时不凭缓存抢占，单会话继续输入后窗口 14221 出现。临时窗口已清理。见 [final-rex](../artifacts/reconnect-terminal-sessions/evidence/final-rex) 和 [no-report](../artifacts/reconnect-terminal-sessions/evidence/no-report)。
- 005: 重新生成 protobuf，Rust 辅助进程构建、cargo check --locked -p beluga --bins --test input_safety、pnpm check、autocomplete tsc --noEmit、zsh -n、新模块 rustfmt 检查、git diff --check 均通过。仅编译回归用例，未运行单元测试或项目测试套件。

## Task Summary

实现代理重连、离线输入跟踪、焦点和编辑状态恢复、候选订阅就绪回放，更新断线回归用例及终端文档。未改旧会话。未实测其他终端应用及发行版更新过程。

## Self Assessment

- Simplicity: A。复用现有有界连接与队列，读线程负责轮换连接，不启动额外常驻重试服务。
- Stability: B。双 PTY、连续重连、后台插入防护和 Rex 已观察，仍需独立检查输入与并发边界。
- Completeness: A。实测离线执行、恢复输入和目录、焦点与候选窗口。没有焦点证据时等待有效焦点或单会话下一次编辑。

## Block

- Reason: 当前 Pi 会话未提供可启动全新上下文、宿主强制只读的子 Agent 工具，无法派发必需的独立审查。
- Unblock when: 宿主提供可以读取任务快照并持久化报告的独立只读 Reviewer 后，核对快照并完成审查与修复闭环。

## Target
- [x] T1: 主服务离线时保持终端可用，服务恢复后已有辅助进程自动重连，同步当前输入、工作目录和焦点，恢复正确会话的补全。

## Result

- T1: 当前工作区构建，执行记录 003–005。双 PTY 断线离线命令正常、两轮目录/输入与焦点恢复，仅聚焦端接受插入；Rex 同一标签页输入 ls 加空格，重启后窗口 14264 可见。未运行项目测试。
- Review gate: Required — 多会话写入安全和断线时序需要只读独立审查。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Stale
- Reason: 涉及 PTY 按键拦截、多线程重连、焦点与候选回放的跨层协作，需要独立审查。
- Snapshot: snapshot:tasks/artifacts/reconnect-terminal-sessions/evidence/1eb8c969f20e3f2f15e7dc93210ce48ccab21c6c52b997ad813d21f72961b926.json#1eb8c969f20e3f2f15e7dc93210ce48ccab21c6c52b997ad813d21f72961b926
- Evidence: Execution Log 003–005，final-pty、final-rex、no-report
- Task fingerprint: 679c0835c6c7c6da9e12a7c8e961586dd909b1463a624fd4a1162f20230db546
