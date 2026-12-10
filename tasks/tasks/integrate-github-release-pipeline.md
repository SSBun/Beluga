# 接入 GitHub CI 与 macOS 自动发行流水线

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-10 14:47) |
| Artifacts | [Artifacts](../artifacts/integrate-github-release-pipeline/) |
| Kind | Task |

## Target

- [ ] T1: GitHub 对源码推送和 PR 执行构建检查，推送版本标签后自动构建并发布对应 macOS GitHub Release。
- [ ] T2: Release 包含可安装产物、签名更新包及合并后的更新清单，版本与标签一致；凭据缺失或构建验签失败时不公开不完整版本。
- [x] T3: 提供 Secrets 配置和发布操作说明，提交并推送流水线，核对可执行的 GitHub 运行结果，明确签名、公证、升级及独立复核的未验证项。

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

### 004 — 0.2.2 标签触发和发行保护

提交 dc84c661324cfc19943367917360ef67efaf6d36 先推送 main，再单独推送 v0.2.2。GitHub CI 48487946083 已通过原先失败的全新 runner 版本／类型检查，arm64 与 Intel 均进入 Build local macOS application。

Release 48487993019 已实际触发，前置检查确认 v0.2.2、构建号 4 与源码一致，随后明确列出缺少 APPLE_CERTIFICATE、APPLE_CERTIFICATE_PASSWORD、APPLE_SIGNING_IDENTITY 及完整公证凭据。构建和发布 job 被跳过；gh release list 读回为空，未创建或公开不完整 Release。该运行验证失败保护，不证明正式构建／公证／下载发布成功。

### 005 — 双架构 CI 完成

GitHub CI 48487946083 最终 conclusion=success，Intel 和 Apple Silicon 两个 job 均成功。实际执行了版本／类型检查、完整本地 App 构建、包内版本／构建号、CPU 架构和严格本地签名核对。通过已登录的 GitHub 网页再次观察到 Summary=Success、2 jobs completed。两份运行 JSON 与 [验证记录](../artifacts/integrate-github-release-pipeline/evidence/verification.md) 已保存。

正式 Release 仍停在 Apple 凭据缺失处，gh release list 为空；不将 CI debug 包构建成功等同于正式签名、公证或客户端升级通过。完成记录后只提交证据／任务状态，使用 skip-ci 避免为无产品代码变化的记录提交重复启动已通过的 native CI；不修改版本标签或产品源码。

## Task Summary

**GitHub Actions**：[.github/workflows](../../.github/workflows/) 新增双架构 CI 和标签发行工作流，固定 Actions commit、最小权限及发行串行控制，普通 PR 不读取发行 Secrets。

**发行与验签**：[scripts](../../scripts/) 调整正式构建、最终 helper 签名和临时钥匙串，新增版本校验、双架构清单合并、draft 资产下载验证及最终公开流程；[tools/update-verifier](../../tools/update-verifier/) 复用官方验证库检查完整更新签名和签名版本。

**客户端更新信任**：[src-tauri](../../src-tauri/) 提交唯一更新公钥、固定 GitHub endpoint 并要求归档签名绑定版本；私钥只保存于仓库外和 GitHub Secret，没有将其写入源码。

**版本和说明**：[项目根目录](../../) 发布 0.2.1 和修复后的 0.2.2 源码标签，更新版本、锁定文件、构建号、CHANGELOG、README 与[自动更新说明](../../docs/自动更新.md)，保留正式发行和升级的限制。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | A | 复用已有正式构建入口、Tauri 格式、官方 Actions 与 minisign-verify；没有自建更新服务或自实现签名算法。 | 新增独立发布脚本与验证 CLI，以在公开之前统一核对两架构产物。 |
| 稳定性 | B | actionlint、本地语法／类型／Rust 检查、实际完整签名拒绝路径通过；GitHub 两架构 CI 均成功，缺 Apple 凭据时实际阻止 Release。 | 正式签名、公证、产物上传和远端验签正向路径未运行；缺独立 Reviewer 工具，不能证明生产发布安全完整。 |
| 完整性 | B | 工作流、更新器适配、Secrets 初始化、配置说明、提交与验证标签及真实 Actions 状态均已交付。 | 尚无 Apple 证书／公证配置，未公开正式 Release，未执行 A → B 升级或独立复核。 |

## Block

- Reason: 正式发行缺少 APPLE_CERTIFICATE、APPLE_CERTIFICATE_PASSWORD、APPLE_SIGNING_IDENTITY 和完整 Apple 公证凭据；Release 48487993019 已据此拒绝继续。当前工具集还缺新鲜只读 Reviewer，R2 独立复核未完成。
- Unblock when: 在 GitHub 配置有效 Developer ID 证书、密码、签名身份和一套完整公证凭据，重新运行 v0.2.2 Release 并核对完整产物、远端下载／更新清单及真实升级；具备独立 Reviewer 工具后完成复核和必要修复。保留已有标签，不用未公证发布替代。

## Result

- T3: 工作流、更新器公钥／endpoint、Secrets 说明和验证修复标签已推送；已登录 GitHub 网页及 API 确认 0.2.2 两架构 CI 成功，Release 48487993019 因缺 Apple 凭据停止且无公开 Release。正式签名、升级与独立复核未完成。见 evidence/verification.md。
- Review gate: Required — 当前没有新鲜只读 Reviewer 工具；保留 R2 独立复核，不用 CI 或自审替代。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 自动发行涉及 Secrets、代码签名、公证、公开资产与客户端更新信任；CI 成功不能替代未运行的正式发行和独立复核。
- Snapshot: snapshot:tasks/artifacts/integrate-github-release-pipeline/evidence/e7cf870b89bcad87e08b08ad7f68ec248b6c3051451fc087e0480a1d32ac49db.json#e7cf870b89bcad87e08b08ad7f68ec248b6c3051451fc087e0480a1d32ac49db
- Evidence: evidence/verification.md；GitHub CI 48487946083 success，Release 48487993019 缺凭据失败；完整签名正负路径本地核对。
- Task fingerprint: 91c21f3af8305d258b6171b3798e4c4e8de797abf1ef41e1b563e1345b8da012
