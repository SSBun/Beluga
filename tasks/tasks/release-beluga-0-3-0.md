# 发布并推送Beluga 0.3.0

| Field | Value |
| --- | --- |
| Status | In Progress (2026-12-12 23:33) |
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

## Target

- [ ] T1: 版本0.3.0和构建号8的元数据、变更记录及当前下载说明一致，本地类型与构建检查通过。
- [ ] T2: 源码与v0.3.0标签推送到SSBun/Beluga，双架构Release及更新清单公开且下载、摘要、更新签名与版本检查通过，保留真实原生验收局限。
