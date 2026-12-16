# F06.4 可信 CLI 帮助与补全

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 10:25) |
| Artifacts | [Artifacts](../artifacts/trusted-cli-help/) |
| Kind | Task |

## Plan

1. 在主设置窗口提供明确的路径授权入口，复用受限时长、输出与生命周期管理的进程执行器。仅保存解析出的安全选项和说明。
2. 保存到独立本地文件。补全窗口只读缓存，在当前命令根层合并，保留内置选项优先级。响应刷新和移除。
3. 检查真实帮助解析、异常回退、两种样式及十语设置界面。

## Execution Log

现有未知命令缺乏规格时会中断解析。需在解析层为已登记命令提供静态选项，避免仅在候选列表末端追加。进程执行复用现有 process_guard，固定参数，不传终端输入。

真实 beluga-term 进程管理器调用临时程序，固定参数且支持带空格路径。浏览器模拟 IPC 核对两种面板及关闭行为。完整路径在规格缺失时未回退，已统一处理本地文件读取失败，重新用独立打包解析器验证路径与命令名。浏览器连接中断后原空间不可用，设置交互改用 jsdom 检查。

## Task Summary

通用设置可读取、查看、刷新和移除可信 CLI 的静态选项。仅主窗口可修改，固定 --help，限时 3 秒，文件独立保存，按版本隔离缓存。已有规格优先，原有动态生成器行为不变。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用现有进程管理器与解析器 | 只支持常见单行格式 |
| Stability | B | 真实临时进程、解析器与模拟窗口分层核对 | 未安装或实测原生设置持久化 |
| Completeness | B | 刷新、删除、别名、等号、关闭文档和内置选项优先已检查 | 未进行设置页像素检查或完整端到端验证 |

## Target
- [x] T1: 用户在设置中明确指定可信本地程序并主动读取 --help，持久化可移除的选项补全与说明，输入时不执行程序，遵守文档开关。

## Result

- T1: 真实进程管理器调用临时 whale-demo，独立原生解析器输出 3 组选项。生产构建模拟 IPC 验证 Classic --output、Modern --format=、关闭仍补全 --verbose。独立前端解析器验证含空格路径、更新删除和 Git 原有 --version 优先，Git 动态调用由模拟桥接拒绝。jsdom 德语简中读取刷新失败删除通过。pnpm build/check、292 条十语、两个包类型检查、离线 Rust 构建、格式与差异检查通过。文件与通知路径静态核对。
- Review gate: Skipped — [no-subagent] 当前宿主无独立只读子代理调度工具
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 本地程序执行与跨窗口缓存
- Snapshot: snapshot:tasks/artifacts/trusted-cli-help/evidence/bf4d29163961bda729bd24ced5093a52397c499d5a6e5cf72f31cc0dfecb74ea.json#bf4d29163961bda729bd24ced5093a52397c499d5a6e5cf72f31cc0dfecb74ea
- Evidence: T1 进程、解析及界面分层验证
- Task fingerprint: 15ed2dc62a97728a97ee88f72c334ee1bec36be63018f0781c153f0b7a17ff9b

## Verification

- Passed: 固定参数、选项、刷新移除、内置优先、构建通过。未安装实测。
