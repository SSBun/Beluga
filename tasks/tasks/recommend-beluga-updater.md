# 评估 Beluga 应用更新方案

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-08 15:55) |
| Kind | Task |

## Scope

评估 Beluga 当前的 macOS 应用内更新选型，在会话交付建议。

## Target
- [x] T1: 结合 Beluga 当前技术栈和分发方式，给出应用内更新首选方案、适用条件与关键取舍。

## Plan

1. 核对打包、签名、原生入口及终端组件路径。
2. 对照官方更新器文档，给出选型、发行产物及首次升级验收建议。

## Execution Log

### 001 — 当前发行基线

当前工作区基于 `dd1d99c`，有既有未提交内容。`src-tauri/Cargo.toml` 使用 Tauri 2，`src-tauri/src/app.rs` 从应用资源中定位终端组件，`package.json` 的本地构建固定 debug，`tauri.conf.json` 引用 debug 终端组件，`scripts/sign-local-app.ts` 默认 ad-hoc 签名。README 记录 macOS 专用、本地开发及未迁入更新能力，Git 当前无远程。已查阅 Tauri Updater、GitHub 流水线、macOS 签名及 Sparkle 官方文档。

### 002 — 选型与兼容性

若通过公开 GitHub Releases 直发，推荐官方 Tauri Updater，静态 `latest.json` 和签名的 `.app.tar.gz` 提供应用内更新，DMG 提供首次安装。Tauri 插件可接入现有构建与主窗口「关于」页。Sparkle 2 提供标准 macOS 更新窗口和增量包，需要将框架和 appcast 纳入 Tauri 发行流程。

发行应包含同架构 release 终端组件，沿用 `com.ssbun.fig-verge` 和稳定的 Developer ID 签名身份，对正式应用完成公证，并通过实际 A → B 升级核对辅助功能授权、设置及终端会话。本机 Rust 为 1.91.0。Tauri 在线指南列出 1.94，发布的 Updater 2.14.1 crate 声明 1.90 及 Tauri 2.12，因此应按实际选定版本与锁定依赖验证构建兼容性。

### 003 — 最终资料核对

最终核对期间 `src-tauri/Cargo.toml` 出现并行变更，重读确认只改主程序名和默认运行目标，Tauri 版本、Rust 要求及终端组件未变。其余受查产品文件哈希与前一次核对一致。未执行构建、测试或运行时升级。

## Task Summary

本次仅交付选型建议，未改动产品组件。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | S | 官方插件、Tauri bundler 和静态更新清单覆盖所需路径，可复用现有「关于」页。 | 实际的 GitHub 发行仓库尚未确定。 |
| 稳定性 | A | 已核对打包入口、终端组件、应用标识、签名方式及发行文档，并说明两套信任机制和升级重启的验收要求。 | 未接入、构建或实测升级，不能据此判断跨版本授权状态。 |
| 完整性 | S | 选型建议含当前基线、采用条件、Sparkle 2 的取舍与首次升级的关键检查。 | 只读评估，未验证选定插件的完整依赖图。 |

## Result

- T1: 对照当前 Tauri 2 打包、签名、终端组件与官方文档，推荐公开 GitHub Releases 上的 Tauri Updater，给出 DMG、签名更新包与静态清单分工、Sparkle 2 取舍及首次升级验收条件。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R0
- State: Current
- Reason: 只读调查并在会话交付选型建议，只有任务生命周期记录发生改动。
- Snapshot: 工作区 dd1d99c；所查八个产品文件 Git blob 列表 SHA-256 ad988f853022d76a667fa1927ef95e03366206209e9f3a12812c246cd4eeff6d；官方资料见 Execution Log 001–002。
- Evidence: 核对 Cargo.toml、package.json、tauri.conf.json、本地签名脚本、应用入口、关于页与终端集成说明。
- Task fingerprint: 7e4f736a684164d2b9f8944dd8ddc4e53704168f1c0b03cecf266ee0c1ae5409

## Verification

- Passed: 已重新核对工作区打包事实及两种更新器的官方能力，选型、条件和取舍均覆盖；未执行构建、测试或应用升级。
