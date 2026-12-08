# 迁移旧版终端补全核心与浮动候选面板

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-07 16:45) |
| Artifacts | [Artifacts](../artifacts/migrate-core-completion/) |
| Kind | Task |

## Target
- [x] T1: 保留 Rust 底层、TypeScript 补全引擎及 React/WebView 架构，提供使用 Tauri 构建、可启动的简单 macOS 应用窗口
- [ ] T2: 完整迁移所选历史版本的核心上下文补全功能及浮动候选面板，包含终端输入集成、规格解析、动态候选、过滤排序、定位、键盘交互和补全写回，并记录功能覆盖及限制
- [ ] T3: 按测试驱动开发验证核心行为，并完成构建和实际终端场景验证，明确尚未通过的条件

## Plan

1. 用户在 macOS 辅助功能列表移除旧 Fig-Verge 条目，使用应用中的“显示当前应用”定位并重新添加当前已修正签名的版本，再核对实际 AX 权限状态。
2. 实际权限恢复后继续真实浮窗和多会话路径；当前仍为临时开发签名，跨构建稳定身份需显式配置有效个人证书，不自动使用公司身份。
3. 刷新完整迁移覆盖及独立审查，保留未完成的 T2/T3。

## Decisions

用户已确认前轮完整目标与 TDD，并明确主应用使用 Tauri。保留旧 Rust、TypeScript 和 React 分工。首版 macOS，以 zsh 和 Terminal.app 作为首个实测入口，不将该入口等同于所有终端兼容。

## Execution Log

### 001 — 开始迁移

桌面目录仅有任务记录。上游基线为 v1.6.0 / 6d13844d6546a5c29e7e121450af1130eb189e7f。采用原版补全包与测试，替换原桌面宿主为 Tauri；保留独立 Rust PTY 层。任务 focus 工具仍绑定 MyWiki，无法识别 Fig-Verge 的 canonical record；所有生命周期命令显式指定 Fig-Verge 工作区，不创建另一份记录。

### 002 — 核心迁入与首轮测试

已迁入十个 TypeScript 工作区包、protobuf 定义，以及 alacritty_terminal 与 shell-color 两个 Rust 包，保留上游 MIT/Apache 许可证。新增 Tauri 主窗口、原版 React 面板宿主桥、Rust JSON API、会话 socket 与 zsh PTY 程序，均尚待原生构建和端到端验证。协议桥先出现模块缺失失败，再实现通过。上游三组核心测试原为 todo；启用后发现异步 mock 缺少 await 和负数超时处理问题，修复后 TypeScript 15 个测试文件通过，284 项通过、1 项原有 todo。初轮并行构建与测试曾产生构建清理竞态，已改为构建完成后顺序验证。Rust 1.91 无法编译自动选中的 Tauri 2.13，已启用 MSRV fallback 并锁定兼容依赖，原生编译进行中。

### 003 — 应用包与阶段验证

Tauri 使用兼容 Rust 1.91 的 2.12.7，JavaScript API 锁定到相同次版本。已生成本地 debug 应用包，主窗口及原版 React 候选前端均能在关闭 Vite 后独立加载。冷启动第一次窄查询曾看到加载瞬间空白，复读完整窗口确认“已就绪”，没有据此修改构建配置。打包应用缺少辅助功能权限；开发进程曾继承的可用权限不能替代该应用权限。

原版 todo 测试已全部转为可执行测试。最终 TypeScript 17 个文件、290 项通过；Rust 工作区 114 项通过，含原虚拟终端回放、应用原生行为、字节路由及 shell-color。修正生成器秒/纳秒协议与毫秒换算，验证实际环境传递和进程组超时清理；按键改为未绑定字节原样转发，覆盖拆包、ESC、粘贴及控制键别名。打包内的 fig-verge-term 已通过真实 zsh PTY 执行和退出验证。类型、构建及本项目 Rust 格式检查均通过。

完整证据与运行边界见 [阶段验证记录](../artifacts/migrate-core-completion/evidence/验证记录.md) 和 [迁移覆盖](../../docs/迁移覆盖.md)。多会话焦点识别仍未完成，当前检测到多个会话时隐藏面板，防止错误写入；实际菜单定位和选择写回未验收。没有启动或宣称通过独立审查，没有将全量迁移标记完成。

### 004 — 主窗口交互纠正

用户要求提供权限设置按钮和功能启停开关，指出不能只展示 Shell 命令标签。此为已接受主窗口目标的交互实现纠正，继续原任务，不另建任务。权限尚未授予不妨碍当前 UI 和启停实现；原生光标等依赖权限的验收仍保留。可复用防错规则：独立应用的核心入口应提供可执行操作及状态反馈，不能仅用底层命令文本替代界面。

### 005 — 主窗口操作实现与实测

已移除主界面的 Shell 命令标签，提供原生权限设置入口、持久化启停开关和一键终端连接。关闭时隐藏面板、向所有会话解除两种按键拦截，并在原生生成器、菜单定位和写回入口实施停用限制；切换瞬间的已拦截按键按原字节回送。开关外观也显式绑定启停状态，并添加对应断言。

原生控制与主窗口交互分别经历缺少实现的测试失败后转绿。当前 TypeScript 18 个文件、294 项通过；Rust 工作区 117 项通过，类型、格式和应用打包通过。实际打包应用已验证关闭/开启、关闭状态重启保留、一键连接后收到真实会话，以及打开正确的 macOS Accessibility 权限页并列出 Fig-Verge。未点击系统授权开关。测试建立的旧终端连接在最终重新打包时已结束，最终应用保持开启、等待授权，可通过按钮重新连接。

新增 [主窗口操作验证](../artifacts/migrate-core-completion/evidence/主窗口操作验证.md) 与实际截图。当前主窗口改动已可操作，但真实浮窗和多会话路径仍保留原限制，独立审查与全量迁移验收没有通过。

### 006 — 授权状态故障定位

用户截图显示系统 Fig-Verge 开关开启，但应用仍显示等待授权。已复现；运行主程序的文件 inode 与当前包内文件一致。只读检查系统 TCC 中本应用的记录，auth_value=2，但保存要求为旧 cdhash 07AFAEF2…，当前代码 cdhash 为 FA659B1E…，不匹配。当前 app 还只有 linker ad-hoc 签名，标识为构建产物名，Info.plist 未绑定、无资源封装，codesign --verify --strict 失败。前端每 1.5 秒轮询实际 AXIsProcessTrusted；不能把该失败仅当成标签刷新问题，也不能据系统开关打开声称当前进程已获授权。

已按 macOS 签名 SOP 核对本地开发目标及主程序/helper。未使用任何私钥；检查到的个人开发证书已过期，不自动使用公司身份。修复采用显式本地签名流程，内层 helper 先签、外层 app 后签并严格验证；临时 ad-hoc 身份仍随代码变化，跨版本稳定身份需显式提供有效个人签名证书。新增真实 macOS 临时 fixture 的签名/资源变化回归测试，以及返回应用立即刷新和定位当前版本的 UI 测试，先观察缺少实现失败再修复。当前已有用户终端会话，更新只重启主应用，保留其 Shell 进程。

### 007 — 签名修复验证与授权恢复边界

已将本地签名接入 build:app，覆盖实际包中 Resources/bin 与 MacOS 的两份终端组件，先内后外签名并逐项严格验证；修复包主标识为 com.ssbun.fig-verge，Info.plist 和资源已封装，主程序及两个 helper 的严格验证均通过。新包代码哈希 4DF962A1…，用系统旧要求执行 codesign -R 检查明确失败，说明旧允许记录不能当作当前代码的授权。

新增返回窗口及页面可见时立即刷新，新增“显示当前应用”入口并实测 Finder 打开正确包目录。297 项 TypeScript 测试、14 项受影响原生测试、类型/格式、打包与签名检查通过。真实签名 fixture 覆盖两份 helper 标识、资源变化失败及重新签名成功；未使用私钥，未修改 TCC 或批准系统权限。

更新时仅退出主应用；为避免修改用户仍在执行的终端组件，将旧包移至 target/permission-fix/previous-running/Fig-Verge.app，现有 fig-verge-term/Shell 仍运行，新主应用已打开，需要重新建立补全连接。当前实际界面仍等待授权；需要用户移除旧条目并重新添加当前版本后再验证，不能声称授权已恢复。详细证据见 [授权状态故障验证](../artifacts/migrate-core-completion/evidence/授权状态故障验证.md)。

## Task Summary

**补全引擎与候选界面**：[packages](../../packages/) 迁入原版 TypeScript 核心、React 候选面板及依赖包，保留许可证；启用原有未运行测试，修复缓存测试、异步 mock 和超时处理，并补充条件候选与协议测试。

**虚拟终端**：[crates](../../crates/) 迁入原版 alacritty_terminal 与 shell-color，调整独立工作区元数据及测试宏依赖。

**原生宿主与终端集成**：[src-tauri](../../src-tauri/) 新增 Tauri 窗口、原生 API、Unix socket 会话、zsh PTY 程序、字节输入路由、辅助功能定位、文件图标、设置与历史存储，以及原生行为测试；补充原生权限设置与终端启动操作、持久化启停、停用时的拦截解除与执行/写回保护。

**应用入口与构建说明**：[src](../../src/) 新增可操作主窗口和旧协议宿主桥，主窗口提供权限按钮、功能开关、连接终端、等待/成功/失败反馈，以及返回窗口刷新和当前应用定位；根目录新增工作区、构建配置与锁文件，[README](../../README.md) 和 [迁移覆盖](../../docs/迁移覆盖.md) 说明运行、许可及尚未完成的边界；[scripts](../../scripts/) 提供真实 PTY 验证及本地签名流程，后者从内层 helper 到主 app，绑定标识与资源并严格验证，默认不使用证书私钥。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| 简洁性 | A | 直接复用原版补全包和虚拟终端，以 Tauri 替换宿主；阶段验证记录列出各层入口 | 原生协议适配仍需独立审查，尚未证明所有核心边界都已覆盖 |
| 稳定性 | B | 本轮 TypeScript 297 项、受影响原生测试 14 项、类型/格式与打包通过，实际签名严格验证通过 | 新包仍未匹配旧授权，用户重新添加后的实际授权和菜单路径未验证 |
| 完整性 | B | 可操作 Tauri 主窗口、原引擎及候选源码、原生适配和可运行应用包已建立 | T2/T3 尚未通过；多会话焦点识别、实际菜单验收、独立审查和最终验证仍需完成 |

## Block

- Reason: 旧系统允许记录绑定旧构建代码身份，无法匹配当前修正签名的应用。新包签名验证已通过，但实际 AX 权限仍为 false，需用户在 macOS 重新添加当前版本；真实浮窗、多会话和完整验收仍未完成。
- Unblock when: 用户在辅助功能列表移除旧 Fig-Verge，再用“显示当前应用”定位的当前包重新添加并开启；运行时 AXIsProcessTrusted 变为 true 后恢复剩余 Plan。不得写入 TCC、自动批准权限，或据旧列表开关开启认定当前代码已授权。

## Result

- T1: 当前应用已补齐正确的本地签名封装与实际包定位入口；主程序和两个终端组件严格签名验证通过，标识 com.ssbun.fig-verge、Info.plist 和资源已绑定。新版已启动；297 项 TypeScript、14 项受影响原生测试及类型/格式检查通过。旧 TCC 要求与当前代码明确不匹配，实际权限恢复待用户重新添加后验证，未勾选 T2/T3。详见 ../artifacts/migrate-core-completion/evidence/授权状态故障验证.md。
- Review gate: Required — 保留 R2 审查义务；当前等待用户为实际新代码重新授权，真实菜单、多会话和全量审查尚未完成，没有独立通过记录。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 签名封装及系统授权身份修复涉及安全边界；签名与回归检查通过，但当前代码尚未获 macOS 重新授权，完整迁移仍需原有独立审查。
- Snapshot: snapshot:tasks/artifacts/migrate-core-completion/evidence/08e4ff63285dd6d0160ad55628e3328af2f4f5d18c1e852c52f60ede7de6e9d9.json#08e4ff63285dd6d0160ad55628e3328af2f4f5d18c1e852c52f60ede7de6e9d9
- Evidence: Execution Log 006/007、Self Assessment 及授权状态故障验证；297 项 TypeScript、14 项受影响原生测试、类型/格式/打包及主程序和两个helper签名严格验证通过；旧授权要求检查明确不匹配，新包实际权限仍待用户确认。
- Task fingerprint: 1f22d6e1fb65626235dff5bea5ea9b248e81604f3f4311bd56620e847c8130ea
