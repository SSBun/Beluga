# 接入 GitHub CI 与 macOS 自动发行流水线

| Field | Value |
| --- | --- |
| Status | In Progress (2026-12-10 14:05) |
| Kind | Task |

## Target

- [ ] T1: GitHub 对源码推送和 PR 执行构建检查，推送版本标签后自动构建并发布对应 macOS GitHub Release。
- [ ] T2: Release 包含可安装产物、签名更新包及合并后的更新清单，版本与标签一致；凭据缺失或构建验签失败时不公开不完整版本。
- [ ] T3: 提供 Secrets 配置和发布操作说明，提交并推送流水线，核对可执行的 GitHub 运行结果，明确签名、公证、升级及独立复核的未验证项。

## Scope

用户已确认上轮展示的 CI／双架构自动发行目标，并授权登录检查 GitHub 状态、发布新的修复版本验证。保留 v0.2.0，不降级为未经公证的正式发布；不会伪造 Apple 凭据。只在明确缺少既有密钥时初始化 Tauri 更新签名，并将私钥安全配置到本仓库 Secrets。

## Plan

1. 普通 main 推送和 PR 执行双架构 macOS 构建及类型检查，不向 PR 提供发行 Secrets。
2. 标签发行先校验版本、变更记录和必要凭据；再独立构建、正式签名、公证、验签并上传两套架构产物。
3. 发布任务合并清单并核对架构、版本、提交、摘要和完整更新签名；先创建 draft 并验证远端资产，再公开 Release，防止覆盖已发布版本或将 latest 降级。
4. 初始化缺失的 Tauri 密钥，仅保存安全的本机私钥与 GitHub Secret，提交公钥和固定更新 endpoint。Apple 证书和公证凭据缺失时明确阻止发行，不生成替代身份。
5. 以 0.2.1／构建号 3 起进行修复版本验证，当前修复为 0.2.2／构建号 4；提交推送并检查真实 GitHub Actions 与 Release 状态，不移动已有标签。
6. 执行适用的静态、构建和发行边界检查，不运行未经要求的项目测试套件。当前没有可用的新鲜只读 Reviewer 工具，保留 R2 独立复核缺口。

## Decisions

复用现有 build-update.ts 和官方 Tauri updater 产物格式；安装产物使用 ZIP（可解压复制 App），更新产物使用 .app.tar.gz。发布必须具备 Developer ID 与公证，不将 Apple Development 或 ad-hoc 当作正式签名。

## Execution Log

### 001 — 授权与 GitHub 基线

用户明确要求完成上轮流程，登录检查 CI/CD，允许发布修复版本。gh API 已确认登录账号 SSBun，公开仓库 Actions enabled、allowed_actions=all；仓库暂无 workflows、Secrets 或 Variables。现有 release script 需要真实 Apple 身份和凭据，当前已知本机没有 Developer ID 身份。已核对 GitHub 官方 runner 文档：macos-15 为 arm64，macos-15-intel 为 Intel；选用官方 Actions 已发布版本并查询固定 commit SHA。当前工具集中没有独立 Reviewer 入口。

### 002 — 流水线实现与本地核对

新增 CI 与 Release 两条工作流，Actions 固定为官方已解析的 commit SHA，pnpm annotated tag 已解析至 commit。CI 用 macos-15／macos-15-intel 构建对应本地 App；Release 包含凭据前置检查、双架构正式构建、临时钥匙串、归档完整签名验证、draft 下载核对、公开资产及固定 latest endpoint 核对。未配置发布凭据时不会创建 Release。

首次生成 Tauri 更新密钥，私钥保存在仓库外的 ~/.config/Beluga/release-signing/updater.key（目录 0700、文件 0600），通过标准输入写入 GitHub TAURI_SIGNING_PRIVATE_KEY Secret；未输出私钥。仅公钥进入源码，同时配置固定 endpoint 和 requireSignedVersion。未导出、上传或生成 Apple 身份。

当前修复版本为 0.2.1，构建号 3。本地 actionlint、Node 语法检查、TypeScript、发行脚本类型检查、Rust locked check 和版本一致性检查通过。使用一次性临时密钥对实际签名验证 CLI 做核对：合法归档通过，错误版本和被篡改字节均被拒绝；未使用正式更新密钥签署测试数据。未运行项目测试套件。

发布流程只生成实际经 Developer ID 签名／公证的 ZIP 与 Tauri 更新归档。源码已补充配置说明；Apple Secrets 与签名身份 Variable 当前仍缺失，正向正式发布不可验证，需通过真实 Actions 核对可执行阶段和失败边界。

### 003 — 真实 0.2.1 CI 失败与根因

提交 a6d22b7950fd20434861dea72d313da6ec4c2c1e 和 v0.2.1 已推送。GitHub CI 48487201670 的 arm64 和 Intel 均在 Check version and source 失败：pnpm check 无法解析 @beluga/proto、解析器和 API 绑定模块。新 runner 尚未生成被 gitignore 排除的 dist／类型输出，本地先前构建已存在这些文件，因此本地类型检查未暴露该顺序问题。已将 pnpm build:packages 放在 CI 和 Release 的 pnpm check 前；不修改类型断言或跳过检查。

首次同时推送新工作流与标签后，已观察到 CI 运行，但未观察到 Release 运行；原因尚未证实。接下来先推送 0.2.2 源码修复，再单独推送新标签验证，保留 v0.2.1 和 v0.2.0。
