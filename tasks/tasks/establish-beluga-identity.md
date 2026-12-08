# 确立 Beluga 独立应用标识

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-08 16:24) |
| Artifacts | [Artifacts](../artifacts/establish-beluga-identity/) |
| Kind | Task |

## Scope

以全新独立应用发行 Beluga，清理当前项目自有的旧身份和兼容逻辑。保留第三方声明、Git 历史、历史任务原件和用户文件原件。仅在隔离环境验证安装和终端接入。

## Target
- [x] T1: 构建产物、应用界面、产品文档和项目自有包与通信标识均使用 Beluga，bundle ID 为 `com.ssbun.beluga`，第三方许可证声明保留。
- [x] T2: 使用独立的应用数据目录、终端辅助程序、Shell 标记和环境变量，移除旧产品身份兼容逻辑；验证干净环境下实际接入终端，保留既有用户数据和 Shell 配置原件。

## Plan

1. 更新原生标识、构建和 Shell 执行链，以及应用自有的前端桥接、工作区包和协议名称。
2. 核对产品文档和归属声明，运行允许的静态检查、打包检查和隔离运行验收。
3. 绑定最终差异与证据，按实际风险处理审查。

## Decisions

用户在展示完整目标后回复「yes」。使用 `com.ssbun.beluga` 以及独立数据和终端集成命名。首次使用新版需为新身份设置终端集成并重新授予辅助功能权限。早期任务为当时的旧身份兼容验收，保留其记录。

## Execution Log

### 001 — 查明现有身份与并行改动

工作区已有另一任务的 Dock 名称、设置页和终端路径识别改动。其 `refresh_application_path` 验证自身生成脚本后刷新同一应用路径，与旧身份无关，应保留。产品旧标识还出现在原生 manifest、Shell 钩子、前端桥接、自有工作区包、protobuf 和产品文档。外部规格依赖仍由已锁定的第三方包和服务提供。当前工具列表未发现支持新启动且隔离为只读的 Reviewer 工具。

### 002 — 更换自有标识与修复干净构建

现有 workspace 包改用 `@beluga`，保留依赖的第三方包、原许可证和上游来源。候选面板通过 Beluga 的 Tauri 入口通信，删除旧宿主后备入口。图标处理将上游规格已有的地址格式转换成 Beluga 的本地图标协议。终端脚本、辅助程序和宿主共享新的数据命名。首次构建发现辅助程序在首次生成之前被基础配置检查，因此将该资源移到打包配置；同时修正终端单元标记改名时出现的变量名冲突。`pnpm install --offline --frozen-lockfile`、protobuf 编译、zsh 语法检查通过，正在重新执行完整本地打包。

### 003 — 最终产物和隔离验收

第一次完整打包后，二进制扫描发现辅助程序的符号表含从旧项目目录复用的 `shell-color` 编译单元绝对路径。刷新该依赖的本地编译缓存，完整重打包并验签。最终 `.app` 和 `dist` 对旧产品标识的字节扫描无匹配，包内标识为 `com.ssbun.beluga`，版本为 `0.1.0`，实际窗口显示 Beluga，补全引擎显示已就绪。主程序、辅助程序和图标资源均存在，严格验签通过。

在新的临时 HOME 启动最终产物，实际经终端集成页安装 Terminal.app 支持。带 Terminal.app 环境标识的真实交互式 zsh 通过 `.zshenv` 启动内置终端辅助程序，成功执行命令和退出，独立 SQLite 历史写入一条成功命令并通过完整性检查。移除集成后，隔离 `.zshenv` 恢复原字节，旧目录的隔离哨兵文件不变，真实 `.zshenv` 的 SHA-256 不变。未授予辅助功能权限，未验证候选定位、选择和写回。未运行项目测试套件。

## Task Summary

**应用身份与打包** [src-tauri](../../src-tauri/) 统一 bundle ID、可执行文件、辅助程序和资源打包方式，应用数据使用独立目录。

**终端集成** [src-tauri/shell](../../src-tauri/shell/) 更新 Shell 标记、钩子和环境变量。保留同一新应用搬移后验证并刷新自身生成脚本的行为。

**前端与应用通信** [packages](../../packages/) 和 [proto](../../proto/) 使用 Beluga 工作区包名与桥接类型，候选界面走 Beluga 的 Tauri 入口。本地图标用 `beluga:`，外部补全规格继续使用其原有依赖接口。

**产品说明** [README](../../README.md) 和 [docs](../../docs/) 以独立应用的身份、目录及接入方式为准，保留来源和许可证。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | A | 沿用 Tauri、现有终端集成与本地打包入口，统一数据目录函数，移除旧产品身份后备入口。 | 自有 npm 包和 protobuf 的名称引用随构建链同步调整，涉及多个工作区包。 |
| 稳定性 | A | 类型、协议、构建、签名、独立 HOME 和真实 zsh 接入与移除均已核对；真实启动文件未变化。 | 验收采用 Terminal.app 环境标识下的隔离 zsh PTY，辅助功能授权后候选交互未实测。 |
| 完整性 | S | 自有名称、独立目录、包内身份、隔离接入和第三方声明均已核对。 | 正式公证与分发不在本次交付范围。 |

## Result

- T1: pnpm check、protobuf 编译、pnpm build:app 和严格验签通过；最终包名及可执行名 Beluga，bundle 标识 com.ssbun.beluga，版本 0.1.0。源码和最终包的旧产品标识扫描无匹配，第三方规格适配和许可保留。
- T2: 通过最终产物在新 HOME 中安装 Shell 支持，真实 zsh PTY 自动接入、命令执行、历史写入及退出成功；移除后启动文件字节、旧目录哨兵与真实启动文件摘要未改变。未授予辅助功能权限，未实测候选定位与写回。
- Review gate: Required — 本次更换应用身份与多个运行时接口，对 Shell 启动、签名和持久化边界有联动影响。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Stale
- Reason: 变更同时涉及 macOS 应用身份、Shell 启动文件和代理、持久化边界以及候选窗口通信与打包，需要独立审查。
- Snapshot: snapshot:tasks/artifacts/establish-beluga-identity/evidence/7cd6d87a6caeb72158ae61015ab3fd2dd74330588e28adc62dce63c05e0d4a77.json#7cd6d87a6caeb72158ae61015ab3fd2dd74330588e28adc62dce63c05e0d4a77
- Evidence: 任务记录第 003 条、T1 和 T2 的最终包、签名及隔离 zsh 接入证据。
- Task fingerprint: 8190eeae841b79c13995aae6acfe4c0aadda63bc8bc08d0f5ae1a7850f636218
## Block

- Reason: 当前 Pi 会话没有可启动独立且由宿主强制只读的审查 Agent 工具。源码、最终应用包和验证证据已绑定快照，必要审查保持 Required。
- Unblock when: Pi 提供能以全新上下文启动并限制为只读的审查 Agent 工具，且该 Agent 可读取当前 Beluga 工作区与任务快照。
