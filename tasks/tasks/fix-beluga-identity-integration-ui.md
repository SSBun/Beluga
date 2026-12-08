# 修复 Beluga Dock 名称、集成识别与设置冗余

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-08 16:05) |
| Artifacts | [Artifacts](../artifacts/fix-beluga-identity-integration-ui/) |
| Kind | Task |
| Parent | prepare-beluga-multilingual-github |

## Scope

属于已确认父目标的第一项：名称、旧集成路径、通用/关于页面精简。保留 bundle 标识、数据目录、终端代理名和许可证。未运行测试。

## Plan

1. 比较原调用链与旧路径脚本。已完成。
2. 将主可执行文件改为 Beluga；仅精确匹配本应用生成模板时更新启动脚本路径。已完成。
3. 实际 Dock、启动首次状态、页面和配置核验后进行独立审查。

## Decisions

主 Rust 包和库继续为 fig-verge，主可执行目标改为 Beluga，因此开发运行及打包均使用同一可见名称。终端代理 fig-verge-term、bundle 标识和数据目录不变。集成状态检测前在后台锁内更新路径；脚本除引用二进制外必须逐字节匹配当前生成模板，手改、非普通文件和更新期间内容变化均拒绝。启动时也在后台执行此更新，不将 I/O 放回主线程。

## Execution Log

### 001 — 定位与修改

installed 原逻辑逐字比较当前二进制路径生成的脚本，移动目录/开发与包切换会令所有原已启用终端显示未安装；点击安装后共同脚本更新导致全部恢复。已替换仅覆盖应用同目录更名的旧刷新逻辑，适配所有受控路径变化。删除通用页整个终端区域及其失效连接状态/命令，关于页移除来源行；相应旧夹具同步。

### 002 — 自检证据

pnpm check、pnpm build:app、严格签名及实际界面均通过。运行中的开发应用进程主程序为 target/debug/Beluga；通过 Dock 窄范围 AX 读取返回 Beluga，打包 CFBundleExecutable 亦为 Beluga。首次进入终端页四行均已安装，未点击安装；见 first-terminal-status.json。simplified-pages.json 核对通用页无终端连接/管理、关于页无来源行。verified.json 固定源码与包 SHA-256，并证明 .zshenv 哈希/权限和启用项不变。未执行测试；未代授辅助功能权限。

## Task Summary

**应用名称与原生状态**：[src-tauri](../../src-tauri/) 统一主可执行文件名称，后台安全刷新受控集成路径，移除不再使用的快捷连接命令。

**设置页面与夹具**：[src](../../src/) 和 [tests](../../tests/) 移除指定的终端区域及来源行，更新受影响的既有夹具。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 用既有枚举、配置生成器和后台锁，统一主目标名称，不增加依赖。 | 需要解析受控模板中的引用路径；完整字节回比限制写入。 |
| Stability | A | 实际首次终端状态、Dock、页面、配置哈希与签名核验通过。 | 未运行测试；手改/符号链接拒绝分支依据静态追踪，不宣称已做负向运行检查。 |
| Completeness | S | 三个目标的界面与运行观察均已保存，保留许可证。 | 授权后候选交互不在此子任务验收范围。 |

## Block

Reason: 第一组修复已完成实现与自检，R2 审查为 Required。当前主会话工具表未提供 subagent 或 subagents_enable；MCP 也无可用于本地只读独立子代理的委派工具，因此未能发起审查。此前会话的审查不能覆盖当前新快照。不用自查或嵌套宿主 CLI 替代。

Unblock when: 主会话恢复可用的原生 subagent 工具，能以 fresh context 和真实只读 read/grep/find/ls 限制启动 Reviewer，并使用 csl_review_config 的精确 launch.model。恢复后先重新核对当前快照与代码，发生漂移则刷新自检和评估，再执行独立审查及后续子任务。

## Target
- [x] T1: 开发运行和应用包的可见应用名称为 Beluga，保留现有数据与终端代理兼容。
- [x] T2: 已有有效终端集成无需点击安装即可准确识别，陈旧路径或异常配置明确处理且不覆盖手改配置。
- [x] T3: 通用页移除终端管理和连接区域，关于页移除来源介绍，保留许可证文件。

## Result

- T1: Dock窄范围AX实际返回Beluga；打包CFBundleExecutable为Beluga，签名通过；evidence/verified.json固定源码与包摘要。
- T2: 开发应用重启后首次进入终端页，四终端直接显示已安装，未点安装；evidence/first-terminal-status.json。既有.zshenv内容/权限与启用项保持。
- T3: evidence/simplified-pages.json实际通用/关于页面无指定冗余，许可证文件保持。
- Review gate: Required — R2受控脚本与身份修改。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Stale
- Reason: 生成Shell脚本的安全路径更新与原生可见身份变更，需独立核对兼容和拒绝边界。
- Snapshot: snapshot:tasks/artifacts/fix-beluga-identity-integration-ui/evidence/559b129d3f7efd2b6cd07e4baf5f0a00c7677e42473fc2fc243bc1ba8c81350e.json#559b129d3f7efd2b6cd07e4baf5f0a00c7677e42473fc2fc243bc1ba8c81350e
- Evidence: Execution Log 002、Result与evidence/verified.json及实际AX记录。
- Task fingerprint: 424656eb1e1be22d8a69c8bfe39e2a9a35e897185a89cfed10634981c88036e1
