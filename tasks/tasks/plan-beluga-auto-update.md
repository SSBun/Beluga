# 规划 Beluga 自动更新接入

| Field | Value |
| --- | --- |
| Status | Pending (2026-12-09 10:58) |
| Kind | Plan |

## Scope

本轮只读规划，不接入代码、不生成密钥、不发布远端资产。方案面向 Mac App Store 外直接分发。

## Target

- [ ] T1: 明确 Beluga 自动更新的实现路径、发布流程和升级验收条件，并说明 Sparkle 2 的适用方式

## Decisions

Beluga 当前是 Tauri 2 应用。按用户提出的 Sparkle 2 方向，建议使用标准更新控制器和薄 Objective-C 桥接，Rust 负责主线程调用；不自行实现下载、替换或重启。实现阶段需先验证桥接链接和最终 bundle 加载。

保持当前 bundle identifier `com.ssbun.beluga`。HTTPS appcast 地址、实际发布仓库、CPU 架构和 Developer ID／公证凭据仍需在执行时核实；现有查询使用 SSBun/Beluga 不能证明其已配置为发布目标。

## Plan

1. 固定兼容的 Sparkle 2 二进制依赖，编译最小 Objective-C 桥接，在应用启动时于主线程创建并持有 SPUStandardUpdaterController，手动入口调用 checkForUpdates:。
2. 将状态菜单现有版本查询接到标准更新器；配置 SUFeedURL、SUPublicEDKey、递增 CFBundleVersion 和更新偏好，自动检查与自动安装分开处理。
3. 调整 Tauri 链接 runpath 和 framework 打包，保留符号链接、可执行权限及所需 XPC／helper；建立 Release 终端组件构建和正式签名、公证入口。
4. 使用 Keychain 保管 EdDSA 私钥，以最终 ZIP 或 DMG 生成 appcast；上传并独立下载验证归档后再发布 HTTPS feed。
5. 从已安装且包含更新器的 A 版本实际升级至 B，核对重启、签名、设置、辅助功能授权、终端集成及后续检查。执行前对齐具体接入范围；本计划不授予实现或发布权限。

## Execution Log

### 001 — 当前基线与官方支持

已核对 Cargo.toml、tauri.conf.json、Info.plist、build.rs、package.json、本地签名脚本及状态菜单命令。现有检查只请求 GitHub latest release 并比较 semver，没有下载或安装路径。当前构建入口固定 debug，终端资源取自 target/debug，本地脚本默认 ad-hoc，仅处理既有终端 helper 和外层 App。它们需扩展后才能作为 Sparkle 正式发行链路。

Sparkle 官方基础文档明确支持非 Xcode 项目手工链接 framework，要求正确 runpath、保留符号链接及权限、嵌入 framework 并使用标准更新控制器。已核对 Sparkle SOP 的签名、发布顺序与两版本验收要求。来源：https://sparkle-project.org/documentation/ 。未构建、运行测试或验证客户端升级。
