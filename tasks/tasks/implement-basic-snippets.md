# 实现 F04.1 基础命令片段

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 21:37) |
| Artifacts | [Artifacts](../artifacts/implement-basic-snippets/) |
| Kind | Task |

## Scope

仅 F04.1。单行片段和单个 ${0} 光标位置，项目用指定根目录及其子目录匹配。保留已有工作区改动，不发布。

## Plan

复用设置导航、现有 Provider、会话目录和带缓冲校验的写回通道。注册本地片段仓库，验证命令和作用域后持久化，在普通候选的自动执行转换之后合并片段。

## Execution Log

- 接入设置页、搜索与增删改、启停及 JSON 文件操作。导入重新分配 ID，作用域内触发词冲突整批拒绝，导出到下载目录新文件。
- 复核智能候选入口和当前会话目录。选用最深匹配目录的启用片段，回退全局，保留两种面板的图标与模板说明。选中后校验会话和输入，禁用片段追加换行，复用光标移动路径。
- 根项目及 autocomplete 类型检查、Rust 离线检查和二进制构建、Vite 临时生产构建和差异检查通过。产物中含设置、事件和候选标识。未运行测试或操作真实终端。

## Task Summary

完成 F04.1 代码接入。设置以中文简体或英文显示。未实现 F04.2，不改动安装版本。当前环境未提供隔离只读子 Agent 调度。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用现有设置和插入链路，独立仓库和 Provider | 使用单行模板 |
| Stability | A | 检查输入控制字符、冲突、会话与自动执行分支，前后端构建通过 | 未实机核对 ZLE 键位及光标 |
| Completeness | A | 设置页至写回路径和两种面板产物已核对 | 未实机验证文件选择和交互 |

## Target
- [x] T1: 在设置中管理、本地保存和 JSON 导入导出全局及项目片段，通过 SnippetProvider 在两种补全面板按触发词展示图标和预览，选中后只插入并定位单个光标。

## Topic

- Schema: task-topic/v1
- Reference: self:feature-todo
- Repository: local
- Revision: 05ff0161a3816ea2838ced98697c14b2fc1bb7323057ebdeeb0d23cef33c0a36
- Applies: F04.1 基础命令片段
- Mode: implementation

## Result

- T1: 从 App 与 SnippetSettings 到 snippets 命令、JSON、本地缓存及目录优先逻辑，smart_candidates 经 providers 和两种界面进入 insertion，独立插入分支不追加执行换行。前后端构建通过，未实机验证。
- Review gate: Skipped — [no-subagent] 宿主没有可调度的隔离只读子 Agent，MCP 复查也没有匹配工具。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 跨端模板持久化和终端写入路径
- Snapshot: snapshot:tasks/artifacts/implement-basic-snippets/evidence/add5d2866d0576e92cfd4a6ad961159d5bfd193e2dbe2d01e87b548d4d6df198.json#add5d2866d0576e92cfd4a6ad961159d5bfd193e2dbe2d01e87b548d4d6df198
- Evidence: 执行日志和 T1 静态核对、构建结果
- Task fingerprint: ee7e05add58176d0f4d3f1cdcded056d4a61028411c6563c5ea810a29cae59f7

## Verification

- Passed: 快照有效，Rust 构建、根和子包类型检查、Vite 生产构建通过，复查 diff 和 rustfmt，无实机及测试结果。
