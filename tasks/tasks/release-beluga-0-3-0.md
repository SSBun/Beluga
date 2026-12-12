# 发布并推送Beluga 0.3.0

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-13 00:32) |
| Artifacts | [Artifacts](../artifacts/release-beluga-0-3-0/) |
| Kind | Task |

## Scope

用户明确授权新版本发行及推送现有本地提交到SSBun/Beluga。新增功能按SemVer提升至0.3.0，macOS build从7提升至8。复用docs/自动更新.md和现有CI/Release工作流，不修改签名密钥、权限、旧标签或流水线，不进行Apple公证或用户桌面故障注入。旧输入安全与升级的独立验收保留未完成说明。

## Plan

1. 同步版本源、Cargo锁、十语言下载版本和变更记录；保留真实0.2.5截图及历史运行证据。
2. 执行本地非测试类型、源码、构建与版本检查，提交并推送main，等待双架构CI。
3. 确认CI后创建新v0.3.0标签并推送，跟踪现有Release流水线。
4. 核实公开双架构资产、latest清单、下载摘要与签名，保存运行链接和发行结果。

## Execution Log

### 001 — 发行前检查与版本决策

初始工作区干净，本地比远端main多13个独立提交；origin为SSBun/Beluga，当前公开latest为v0.2.5、build7。GitHub以SSBun账号登录，既有更新签名Secret存在。已完整读取项目发行文档和CI/Release入口，沿用先main CI后tag发行顺序。版本选择0.3.0/build8，对新功能不做补丁号发布；说明明确未完成原生Quit/焦点/拖拽及独立R2/A→B验收，不改写旧任务状态。

### 002 — 本地准备通过

Tauri为版本源，Cargo workspace与package.json同步0.3.0/build8；cargo check自动更新锁中的四个工作区包版本，没有依赖升级。CHANGELOG完整列出新功能、保护改动及未完成验证；十语言仅更新当前下载版本/build，保留真实0.2.5截图与历史CI事实。Rust检查、根TypeScript、前端完整构建、发行版本校验、构建脚本类型/语法检查与git diff空白均通过，未运行测试套件。已再次fetch main并核实可快进，准备提交与推送main进入双架构CI。

### 003 — 源码推送与CI开始

发布准备提交07a898892291cdfcff23fb9003f8ba9d3cd16ce1已快进推送origin/main，包含前轮13个本地提交和本轮版本元数据；远端已启动CI 48992550982（https://github.com/SSBun/Beluga/actions/runs/48992550982）。等待Apple Silicon与Intel两条构建通过后，再创建指向该源码提交的新标签；当前未创建Release或移动旧标签。

### 004 — 补齐分发许可

等待CI时核对新增图标的分发入口，发现Modern Bootstrap图标MIT许可仅在源码assets目录；补充原字节副本到public/licenses/bootstrap-icons.txt，使Tauri静态资产包含声明，与既有GitHub图标许可分发方式一致。此项只补充已有资产许可，不改变功能、版本或发行流程；以包含该副本的新源码重新运行CI，旧07a8988不作为最终tag目标。

### 005 — 双架构CI通过

包含许可副本的源码5e7ac4770346b8360a01ddfeda052df8d771002d已推送；CI 48993168516（https://github.com/SSBun/Beluga/actions/runs/48993168516）两架构全部success，包括实际App的版本/build、架构和codesign检查。初轮48992550982因新提交由既有并发策略取消，并非代码失败。补充许可后本地重新构建，dist中两份MIT声明均与源文件逐字节一致。本地发行验签工具0.3.0亦已编译。准备仅在新标签不存在时将v0.3.0指向已验证的5e7ac47，不移动旧版本。

### 006 — 标签推送与正式构建

v0.3.0 annotated tag对象01a4749b2fe5d1d8ad26bce47daa191c282b57c1已推送，远端peel精确为5e7ac4770346b8360a01ddfeda052df8d771002d。Release运行48995032782（https://github.com/SSBun/Beluga/actions/runs/48995032782）已通过前置检查并启动两架构正式构建；目前未公开新Release，继续等待归档、清单及公开下载验签环节。

### 007 — Apple Silicon正式产物通过

Release的aarch64构建成功，产物已下载到target/release-verification/v0.3.0/ci-aarch64。build-info确认0.3.0/build8、源码5e7ac47、ad-hoc且notarized=false；本地0.3.0验签工具使用既有updater.pub验证归档成功。当前仍等待Intel正式构建；这不是公开下载验收。后续独立下载脚本在/tmp/beluga_verify_release.py，按manifest/aarch64/x86_64阶段检查公开latest、签名、摘要、Info.plist与两个Mach-O架构。

### 008 — 正式发行与独立公开下载检查通过

Release 48995032782全部success，双架构正式构建、清单合并、草稿资产下载摘要/签名核对、公开发布及匿名下载检查均完成。v0.3.0已公开并成为Latest，11个资产齐备。

另从固定公开latest端点读取0.3.0与两平台清单，独立匿名下载两个更新归档及各自sig/sha256：SHA-256、GitHub资产大小/摘要、完整更新签名与trusted version均通过。直接读取签名归档中的Info.plist，两个App均为0.3.0/build8、com.ssbun.beluga；主程序及helper的Mach-O CPU分别匹配aarch64/x86_64。源tag远端peel仍为5e7ac47，origin/main已包含全部源提交。相关结果保存于release.json、release-run.json、两份verification.json及delivery.json。

## Task Summary

**版本与文档** [项目根目录](../../)：同步0.3.0/build8、Cargo生成锁、十语言下载版本和发布说明，保留真实历史截图及未完成验证事实。

**图标许可** [public/licenses](../../public/licenses/)：补充Bootstrap图标MIT声明，重建后与Primer声明共同进入分发目录，源许可内容不变。

**远程发行** [SSBun/Beluga](https://github.com/SSBun/Beluga)：推送既有本地提交和发布准备提交，v0.3.0指向已通过双架构CI的5e7ac47；发布11项正式资产和统一latest，独立公开下载验签与版本/架构核对通过。

**发行记录** [tasks](../)：保存本地检查、CI/发行运行和独立下载核对结果；旧输入安全及升级验收状态未修改。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | S | 复用既有CI/Release与更新密钥，只同步版本/文档并补一个静态许可副本；没有重复发行脚本或签名流程。 | 临时独立下载检查脚本留在本机，持久化核对结果而非重复实现产品功能。 |
| 稳定性 | A | 两架构CI及发行全部成功，公开11资产由流水线回读核对；两个更新包再次独立验签、摘要、版本/build/架构匹配，固定latest为0.3.0。 | ad-hoc且未公证；没有运行用户Mac的故障注入或真实客户端A→B升级；未运行测试套件。 |
| 完整性 | S | 元数据、锁、十语言下载说明、源码main、annotated tag、双架构安装/更新资产与latest均完成，记录明确旧原生/R2边界。 | 本任务只认证发行链路，旧输入安全独立审查、原生Quit/焦点/拖拽与升级连续性仍需单独验收。 |

## Target
- [x] T1: 版本0.3.0和构建号8的元数据、变更记录及当前下载说明一致，本地类型与构建检查通过。
- [x] T2: 源码与v0.3.0标签推送到SSBun/Beluga，双架构Release及更新清单公开且下载、摘要、更新签名与版本检查通过，保留真实原生验收局限。

## Result

- T1: Tauri/Cargo/package及Cargo自动生成锁一致为0.3.0，build8；十语言下载说明与CHANGELOG同步且保留历史截图/未验证边界。Rust、TypeScript、前端构建、版本及构建脚本检查通过，两个图标许可随包分发。
- T2: main与v0.3.0已推送SSBun/Beluga，源码tag=5e7ac47；双架构CI 48993168516及Release 48995032782全部success，v0.3.0公开且Latest、11资产齐备。独立匿名下载两个更新包，摘要/签名/版本/build/主程序及helper架构全部匹配；固定latest为0.3.0。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 本轮仅版本/文档及静态许可数据，执行固定仓库既有发行流程；不改签名权限、发布算法或旧功能验证结论。
- Snapshot: git-tag:v0.3.0@5e7ac4770346b8360a01ddfeda052df8d771002d; delivery:tasks/artifacts/release-beluga-0-3-0/evidence/delivery.json#sha256:7b6c4323701def087fa9f7e127bee397529e16e6359e489667b37b359bbd5504
- Evidence: Execution Log 001–008及evidence/delivery.json、ci.json、release-run.json、release.json和两架构verification.json。
- Result clarity: 用户明确授权新版本发行与推送；按新增功能选0.3.0/build8，复用现有双架构GitHub Release及更新地址。
- Bounded impact: 改动为版本、Cargo生成锁、当前下载说明和一个已有MIT许可副本；发行行为沿用既有固定仓库/公钥/工作流，不移动旧标签或覆盖旧资产。
- Low risk: 本轮未引入权限或安全逻辑变更；既有校验限制版本、源码、双架构、摘要与签名，禁止覆盖已公开发行，且远程动作由当前用户明确授权。旧R2和原生生命周期义务保持不变，不以本次发行认证实现安全。
- Sufficient verification: 本地非测试检查、两架构CI/Release和公开11资产回读成功，额外下载两个归档独立核对完整签名与trusted version、SHA、Info.plist及Mach-O架构，源tag与远程main一致。
- Task fingerprint: 1e821b24b8f34100d699ad092699305b91c75078e8fe8886b638fef3156495d8

## Verification

- Passed: v0.3.0/build8已公开成为Latest，11个资产完整，固定端点版本0.3.0，源tag为5e7ac47。独立公开更新包检查通过；未运行测试套件，不声称Apple公证、真实A→B升级或输入安全独立审查通过。最后仅推送本任务的完成记录与证据。
