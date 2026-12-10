# 接入 GitHub CI 与 macOS 自动发行流水线

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-10 16:57) |
| Artifacts | [Artifacts](../artifacts/integrate-github-release-pipeline/) |
| Kind | Task |

## Target
- [x] T1: GitHub 对源码推送和 PR 执行构建检查，推送版本标签后自动构建并发布对应 macOS GitHub Release。
- [x] T2: Release 包含 ad-hoc 签名且未公证的可安装产物、经 Tauri 完整签名验证的更新包及合并清单，版本与标签一致并明确分发限制；缺少更新签名密钥或构建验签失败时不公开不完整版本。
- [x] T3: 提供 Secrets 配置和发布操作说明，提交并推送流水线，核对可执行的 GitHub 运行结果，明确签名、公证、升级及独立复核的未验证项。

## Scope

用户已确认 CI／双架构自动发行，并授权登录检查 GitHub 状态、发布新的修复版本验证。用户随后明确说明没有付费 Apple 证书，并接受免费分发方案：应用使用 ad-hoc 签名，不进行公证；首次打开可能需要手动允许，辅助功能权限连续性需实测。保留既有标签和 Tauri 更新密钥，发布说明与更新说明明确标注限制。

## Plan

1. 普通 main 推送和 PR 执行双架构 macOS 构建及类型检查，不向 PR 提供发行 Secrets。
2. 标签发行校验版本、变更记录和 Tauri 更新密钥；再独立构建、ad-hoc 签名、完整更新签名验证并上传两架构产物，不使用 Apple 证书或公证。
3. 发布任务合并清单并核对架构、版本、提交、摘要和完整更新签名；先创建 draft 并验证远端资产，再公开 Release，防止覆盖已发布版本或将 latest 降级。
4. 复用已保存的 Tauri 签名密钥和客户端公钥，移除 Apple Secrets、证书导入及公证步骤；发布元数据明确 codeSigning=ad-hoc、notarized=false。
5. 当前修复版本为 0.2.5／构建号 7；提交推送并实际检查双架构构建、Release 下载与清单。0.2.4 已公开且完整下载验签，0.2.5 消除首次创建草稿的复制延迟窗口；后续仍递增补丁号，不移动既有标签。
6. 执行适用的静态、构建和发行边界检查，不运行未经要求的项目测试套件。当前没有可用的新鲜只读 Reviewer 工具，保留 R2 独立复核缺口。

## Decisions

复用 build-update.ts、官方 Tauri updater 格式和现有更新签名密钥。安装产物为 ZIP，更新产物为 .app.tar.gz。当前发行模式为用户明确接受的 ad-hoc／未公证分发，不能声称具备 Developer ID、Apple 公证或 Gatekeeper 正常分发信任。Tauri 更新签名和版本绑定仍必须通过完整验证。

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

### 006 — 用户接受免费分发方案

用户说明没有付费 Apple 开发者证书，随后明确接受 ad-hoc 签名、未公证的双架构发布和 Tauri 更新签名方案，并接受首次 Gatekeeper 手动允许与权限连续性需实测的限制。该授权替代之前的 Apple 凭据阻塞条件，不替代真实下载／更新验收和独立复核。当前 GitHub 仍只有 TAURI_SIGNING_PRIVATE_KEY，公开 Release 为空，工作区产品源码干净；复用同一密钥，不重新生成或轮换。

### 007 — ad-hoc 流程实现与本地检查

当前版本调整为 0.2.3／构建号 5。Release 只读取现有 Tauri 更新密钥，移除全部 Apple Secrets／Variables、证书导入、公证与 Gatekeeper 通过断言。helper 和 App 均强制 ad-hoc，完整 Tauri 签名与签名版本绑定保持不变。构建子进程过滤 APPLE_* 环境变量，避免残留环境触发 Apple 服务。

构建元数据与清单新增 codeSigning=ad-hoc、notarized=false；发布合并时检查两架构一致。Release 标题及更新说明明确注明首次打开和权限限制。用户可用 --adhoc 显式运行构建，旧 --notarize 不再接受。

本地版本、Node 语法、TypeScript、发行脚本类型、Rust verifier 和 actionlint 检查通过。前置检查实际验证：移除所有 Apple 环境变量，仅提供现有 Tauri 私钥即可通过；缺该私钥仍拒绝，未输出私钥内容。下一步提交并推送源码与新标签，运行真实打包和发布验证，不移动旧标签。

### 008 — 新标签与真实本地 release 归档

已提交并推送 8f962bc9999720ddffeaa119ebe04bb3503c2134，新增 v0.2.3，不修改旧标签。GitHub Release run 48493747388 的前置检查成功，两架构正在 release 构建；CI run 48493738889 正在构建两架构。

本地从同一版本提交执行 pnpm build:update --adhoc 已成功。实际生成 24.95 MiB App、12.95 MiB 更新归档、安装 ZIP、签名、摘要和清单；检查了 App／helper 的 ad-hoc 签名、版本、构建号与架构，并分别解开 ZIP／更新归档复核。生产更新密钥生成的完整 Tauri 签名与 0.2.3 版本绑定核对成功，未使用 Apple 证书或公证，未安装或重启当前运行应用。

另以错误分发元数据调用 verify，确认声称 Developer ID／已公证的输入在上传前被拒绝。仍需等待远端两架构与公开 Release 下载验证，当前不声称发布成功。

### 009 — 复现并修正草稿查询问题

用户授权的草稿恢复验证暴露发布脚本缺陷：创建 v0.2.3 空私有草稿后，GitHub GET releases/tags/v0.2.3 返回 404；列表接口和按 ID 查询可见 draft=true、assets=0。实际草稿 ID 为 476308411，证据保存在 evidence/draft-query-0.2.3.json。官方接口说明也明确按标签接口查询已公开 Release。

已取消 Release run 48493747388，清理本次创建的空私有草稿，保留 v0.2.3 标签，不公开或覆盖不完整资产。该 run 的 Apple Silicon release 构建已成功，Intel 构建取消前尚未完成。普通 CI run 48493738889 继续运行。

releaseByTag 改为分页列表按标签取得唯一 ID，再按 ID 读取完整状态；多候选、认证及 API 错误均拒绝自动处理。对本次真实草稿执行相同列表／ID 命令，确认读取成功后清理。版本递增为 0.2.4／构建号 6，重新验证完整自动发布流程。

### 010 — 0.2.4 修复候选验证

已提交并推送 d5ecdb64d99047ac172ff715bb788a20f763e229 及 v0.2.4。CI run 48496888182 和 Release run 48496895272 已触发，Release 前置检查成功，Apple Silicon 普通 CI 成功。0.2.3 普通 CI 48493738889 最终两架构均成功。

0.2.4 本地 release 构建、ZIP／更新归档解包复核及生产更新密钥的完整签名与版本绑定再次通过；构建号为 6。此次未手动创建 0.2.4 草稿，等待流水线实际完成首次草稿创建、上传、独立下载、公开发布和 endpoint 检查。

### 011 — 0.2.4 公开成功与首次创建路径修正

Release run 48496895272 的两架构构建和合并验签成功；首次发布 job 创建草稿 476334346 后立即再读列表，未取得预期状态，因而失败在上传之前，只留下空草稿。仅重跑失败的发布 job 后成功，复用原构建产物，没有重签或覆盖已公开归档；run attempt 2 最终 success，公开 v0.2.4 共 11 个资产。

已独立无认证下载固定 endpoint 与双架构全部公开文件，检查摘要、完整更新签名和版本绑定；解包 ZIP／tar 后检查 App、三处代码对象、版本 0.2.4、构建号 6、标识和 CPU 架构。随后逐个与原 GitHub CI build-info 比对，全部 11 个文件与合并清单一致。证据见 public-0.2.4-verification.json、public-0.2.4-latest.json、双架构 ci-0.2.4-*-build-info.json 和 release-0.2.4.json。没有安装或重启用户应用，真实 A → B 仍未验证。

该失败模式与 GitHub CLI 官方已确认的 release 列表复制延迟一致：https://github.com/cli/cli/issues/6599 。为消除首次创建对即时列表可见性的依赖，改用 POST 返回的完整 draft 对象和 ID；后续核对均按 ID，只有开始恢复已有版本时才列表查询。同时通过远端 peeled tag 核对构建源码提交。

使用既有 v0.2.3 标签做一次空私有草稿 API 验证：POST 直接返回有效 ID，立即按 ID 读取成功，再清理空草稿并确认 latest 仍为 0.2.4。证据见 draft-post-response.json。版本递增 0.2.5／构建号 7，等待新的首次完整自动发行，不将重跑成功冒充首次路径已验证。

### 012 — 0.2.5 首次路径运行中

已提交并推送 17d7d9b3c21e31d179ce0d8c00e01ec7d87afc31 与 v0.2.5，版本 0.2.5／构建号 7。CI run 48502918542、Release run 48502926904 已触发；Release 前置检查成功，Intel release 正在构建，ARM runner 暂时排队。当前未手动创建 0.2.5 草稿，公开 latest 仍为已验证的 0.2.4。

新源码在创建前核对远端标签的 peeled commit，直接采用 POST 返回的完整草稿对象和 ID；资产上传后及公开后均按同一 ID 读取，不再次依赖列表。没有改动 Apple 配置、更新公钥或私钥，也没有重启现有应用。当前等待新的首次完整自动发布结果。

### 013 — 0.2.5 首次自动发行与独立核对成功

CI 48502918542 与 Release 48502926904 均为 run attempt 1 success，源码 17d7d9b3c21e31d179ce0d8c00e01ec7d87afc31。两种架构构建、远端标签核对、首次 POST 创建草稿、资产上传、草稿下载验签、公开发布和固定 endpoint 检查全部通过，没有手动创建 0.2.5 草稿或重跑发布 job。

已独立下载原 CI 两架构产物并运行 release.mjs verify，通过版本、构建号、源码提交、分发模式、摘要、完整签名和合并清单核对。随后无认证下载全部 11 个公开文件，逐项与原 CI metadata 比对，ZIP／更新 tar.gz 分别解包后检查版本 0.2.5、构建号 7、标识、CPU 架构及 App／两份 helper 的 ad-hoc 签名，均通过。固定 endpoint 原始字节与合并清单一致，当前 latest 为 0.2.5。

已在登录账号 SSBun 的 GitHub 页面确认 0.2.5 为 Latest、分发限制可见、11 个上传资产和 2 个自动生成源码归档可见；保存 github-release-0.2.5.jpg 后关闭本次浏览器任务。没有改动已公开 0.2.4 的归档或既有标签，没有更换更新密钥，没有安装或重启用户应用。

发行目标已由真实运行与公开资产支持；真实客户端升级／权限连续性不在本轮已实测结论内。没有可用的新鲜只读 Reviewer 工具，R2 独立复核保持 Required，任务不冒充完成该质量闸门。

### 014 — 证据提交后的快照身份刷新

发布证据已由 e9ccbba 提交并推送。随后 check-evidence 发现首次快照在证据仍未跟踪时捕获，其 Git 身份与提交后的已跟踪状态不同；文件内容和公开资产校验结果未变化。仅刷新已跟踪证据的快照绑定与评估，不改产品源码、发布资产或标签。独立 Reviewer 仍不可用，Required 保留，修正存档后继续保持 Blocked。

## Task Summary

**GitHub Actions**：[.github/workflows](../../.github/workflows/) 提供双架构 CI 和标签发行，固定 Actions commit、最小权限及发行串行控制。0.2.5 的源码推送 CI 和首次标签发行均实际成功；PR 触发器、同一构建路径和权限仅做静态核对，未创建或运行真实 PR。

**免费发行与验签**：[scripts](../../scripts/) 使用 ad-hoc 签名，不导入 Apple 证书或公证。最终 helper 先签，App 后签；ZIP 和更新归档分别解包核对。首次草稿直接使用创建 API 返回的 ID，后续按 ID 核对，避免列表复制延迟。[验证 CLI](../../tools/update-verifier/) 复用 minisign-verify 检查完整更新签名和签名版本。

**客户端更新信任**：[src-tauri](../../src-tauri/) 固定唯一更新公钥与 GitHub latest endpoint，要求归档签名绑定版本。私钥保持原值，仍仅在仓库外受限目录及 GitHub Secret 中。

**已公开版本**：[0.2.4](https://github.com/SSBun/Beluga/releases/tag/v0.2.4) 和 [0.2.5](https://github.com/SSBun/Beluga/releases/tag/v0.2.5) 各提供两架构 ZIP、Tauri 更新包、签名、摘要和合并清单。0.2.5／构建号 7 为当前 latest，源码 17d7d9b。两版公开资产均独立下载并与原 CI 逐项匹配。

**说明与边界**：[自动更新说明](../../docs/自动更新.md)、README 和 CHANGELOG 说明免费分发、首次手动允许、0.2.0 手动安装一次、权限连续性和实际升级未验证。没有运行单元测试或项目测试套件。没有新鲜独立 Reviewer，保留 Required。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | A | 复用 Tauri 官方产物、官方 Actions 与 minisign-verify，移除临时钥匙串和 Apple 凭据路径；直接采用创建响应 ID 处理真实根因。 | 独立 Node 发布脚本与 Rust 验证 CLI 仍需维护，用于跨架构合并、完整签名与远端字节核对。 |
| 稳定性 | A | 0.2.5 首次 CI／Release 成功；双架构原 CI 与公开文件、完整更新签名、实际 App 版本／架构／ad-hoc 签名均核对；缺密钥、错误分发元数据、篡改／版本错误保护有证据。 | 等级只覆盖本任务发行路径；未运行真实 PR、原生 A → B 安装重启、设置保留或辅助功能权限连续性。公证与 Gatekeeper 信任不属于本分发模式。 |
| 完整性 | B | 用户接受的免费发行、现有更新密钥、双架构资产、公开 endpoint、操作说明及真实运行证据已交付。 | 必需的 R2 独立复核报告缺失；当前无新鲜只读 Reviewer 工具，不能关闭质量闸门，任务保持 Blocked。 |

## Result

- T1: v0.2.5／17d7d9b：源码推送 CI 48502918542 双架构 success；标签 Release 48502926904 run attempt 1 全部 success，包括首次创建、验签与公开下载。PR 仅静态确认同一 YAML job 与 read 权限，未实际创建 PR。证据 evidence/ci-0.2.5.json、release-0.2.5.json。
- T2: 已公开 v0.2.5／构建号7：双架构 ZIP、完整签名更新包、摘要与合并 latest 共11个上传文件；无认证独立下载与原 CI metadata 全匹配，解包检查版本／架构及三处代码对象 ad-hoc 签名通过，签名绑定0.2.5。固定 endpoint 字节一致；0.2.4 与旧标签未覆盖。缺密钥、错误分发模式和错误签名／版本拒绝路径有证据。见 evidence/public-0.2.5-verification.json、public-0.2.5-latest.json、verification.md。
- T3: README、CHANGELOG、docs/自动更新.md 与工作流已推送，说明仅需原 Tauri 更新 Secret、ad-hoc／未公证及首次允许／权限限制；登录 SSBun 的 GitHub 页面显示0.2.5 Latest与全部上传资产。无Apple前置条件，无安装重启、真实客户端A→B、权限连续性或独立复核的通过声明，未运行项目测试套件。见 evidence/verification.md、github-release-0.2.5.jpg。
- Review gate: Required — 没有可用的新鲜只读 Reviewer 工具；未派发或伪造独立复核，不以主 Agent 自查替代。
## Block

- Reason: 当前工具没有可派发的新鲜只读 Reviewer；R2 独立复核为 Required，不能以主 Agent 自查或 CI／Release 成功替代。已公开 0.2.5 的发行与下载核对结果保留，不回退为缺 Apple 凭据阻塞。
- Unblock when: 可使用具备实际只读隔离、源码／公开资产访问和报告持久化能力的新鲜 subagent，针对本任务当前快照完成 task-review 并处理发现。客户端 A → B 与权限连续性仍明确为本轮未实测边界，不伪造结果。

## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 涉及持久更新密钥、公开资产与客户端更新信任；0.2.5 的发行及公开核对成功，既有独立复核义务保持 Required。
- Snapshot: snapshot:tasks/artifacts/integrate-github-release-pipeline/evidence/e3063fb0de5d7d682126f15e9c48aba401a12686fc37987d075b981040c381b4.json#e3063fb0de5d7d682126f15e9c48aba401a12686fc37987d075b981040c381b4
- Evidence: evidence/verification.md、public-0.2.5-verification.json；CI 48502918542／Release 48502926904 attempt 1 success；证据现已提交，刷新 Git 身份，字节未变化。
- Task fingerprint: 64ac0b2ef67a142fd4c6a16962dbf357ca2a40093993d2f3fca2ff518e8e1ab5
