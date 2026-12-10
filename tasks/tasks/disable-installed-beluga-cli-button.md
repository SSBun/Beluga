# 显示 Beluga 命令的安装状态

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-08 23:42) |
| Artifacts | [Artifacts](../artifacts/disable-installed-beluga-cli-button/) |
| Kind | Task |

## Target
- [x] T1: 安装时按钮显示正在安装并禁用，成功后显示已安装并禁用，页面提示新开 zsh；失败时显示原因且允许重试。
- [x] T2: 打开终端集成页时读取实际安装状态，已安装的当前 Beluga 命令显示已安装且禁用；安装缺失或需要更新时可再次安装，保留其他同名命令。

## Decisions

用户确认安装按钮按实际安装状态禁用。沿用页面内成功反馈和失败提示。

## Execution Log

### 001 — 安装状态与按钮反馈

在已有安装器内复用命令路径、应用数据路径与 zsh 启动区块判定。新状态查询为主窗口只读入口，仅在终端集成页按需调用。按钮安装时禁用，成功后即时进入已安装状态，状态查询以请求版本排除安装前的陈旧结果。十种现有界面语言均补充按钮文案。

类型检查、本地构建及签名通过。隔离目录中的安装器状态检查通过，覆盖首次安装、当前版本、旧或损坏的副本、缺少 PATH 区块、外部同名文件及重新安装。

### 002 — 实际前端反馈与核验边界

使用打包前端产物和模拟 Tauri IPC，在浏览器中观察了「正在安装」禁用、安装错误和重新可点、安装成功后「已安装」禁用以及「新开 zsh」反馈。重载后从状态查询恢复为已安装，未重复调用安装。Rust 安装函数和状态函数在隔离目录中以最终签名包内辅助程序重新交叉核对。实际用户配置已有 23:30 由先前操作生成的 CLI 区块及命令副本，早于本任务；其副本和当前调试包文件不同，当前状态显示可更新符合判定。此次验证未操作实际用户配置。

当前隔离原生设置窗口仍与前一 CLI 任务一样未渲染内容。未在该窗口实测点击，浏览器真实前端交互与 Rust 状态验证分别记录。未运行项目测试套件。

## Task Summary

**安装按钮** [设置页](../../src/App.tsx) 读取安装状态、显示安装进度和已安装，并保持成功提示和失败后重试。

**安装状态** [CLI 安装器](../../src-tauri/src/cli_install.rs) 和主窗口命令复用路径与启动区块判定，核对实际命令链接、可执行文件与包内副本。十种现有界面语言均提供按钮状态文案。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | S | 复用现有写入检查、按钮反馈与终端集成页查询时机，新增只读安装状态。 | 未覆盖其他 Shell 的命令发现方式。 |
| 稳定性 | A | 浏览器实际前端交互覆盖成功、错误和重载。Rust 实际路径覆盖旧副本、同名命令与启动区块缺失。 | 原生窗口为空白，IPC 连通覆盖为编译及前后端分层核验。 |
| 完整性 | A | 进度、结果、持久禁用、可重试和本地化均交付。 | 存量 CLI 任务的原生安装端到端和独立审查状态仍待处理。 |

## Result

- T1: 在构建前端实测正在安装时禁用、成功时禁用并显示新 zsh 提示、失败后可重试。Tauri IPC 在该浏览器验证中模拟。
- T2: 浏览器重载后查询并显示已安装；原生状态函数在隔离目录实测当前副本、旧副本、PATH 区块缺失及同名文件保护。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 小范围状态读取和按钮反馈，复用已有安装语义，未扩大安装写入范围。
- Snapshot: snapshot:tasks/artifacts/disable-installed-beluga-cli-button/evidence/0e6ee4fba206a6a3c76e2196cd1d1f19a50ab4952e74a139e7f5514462f40ada.json#0e6ee4fba206a6a3c76e2196cd1d1f19a50ab4952e74a139e7f5514462f40ada
- Evidence: Execution Log 001–002 的按钮交互、隔离目录安装状态、类型与打包检查。
- Result clarity: 用户确认按钮的安装中、已安装及失败重试状态。
- Bounded impact: 新增主窗口只读状态命令与安装按钮展示，沿用原有安装操作。
- Low risk: 状态检查只读；隔离验证确认未知同名文件保留。
- Sufficient verification: 实际打包前端通过模拟 IPC 验证按钮流，Rust 状态逻辑以最终随包辅助程序实测；原生设置窗口仍为空白，未执行原生按钮点击。
- Task fingerprint: ef14f6999ab0c17e7c89ceb82556c2cd5687099a2efb045e46fa70fab0e0a124

## Verification

- Passed: 当前源码类型检查、差异检查、签名及内容快照核对通过。未运行项目测试套件，原生 GUI 限制仍在。
