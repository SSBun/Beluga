# 整合内部补全源与项目历史排序

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 17:30) |
| Artifacts | [Artifacts](../artifacts/beluga-completion-sources/) |
| Kind | Task |
| Parent | beluga-smart-completion |

## Plan

沿用现有规格与文件候选，在原有排序入口合并异步项目和历史候选。原生服务限制访问会话目录，统一历史读写策略。

## Execution Log

- 复查现有补全入口、历史加载、选择索引和 Rust 写入路径。保留原有规格生成器，新增两个异步来源，输入更新时取消调度并丢弃迟到结果。
- 增加项目解析和两秒缓存。Git 文件状态使用现有受限进程调用。历史排序参考最近一万条记录，过滤敏感格式，新增历史管理界面。默认不清除旧数据。
- 工作区同时有其他会话变更。检查当前快照的前端构建、两个 TypeScript 项目和 Rust 编译，不运行测试。未提供新隔离只读子 Agent 工具。

## Task Summary

候选面板复用原有两种样式。新来源在前端取消过期结果，已启动的原生工作可能继续结束。历史设置为简中和英文，其他语言回退英文。未实测交互和耗时。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用会话、数据库、现有候选和进程管理 | 新增元数据解析依赖 |
| Stability | A | 类型检查、Vite 构建、Rust 编译与静态调用链核对 | 未运行真实终端和性能测量 |
| Completeness | A | 核对异步来源、四类项目、排序及设置到存储入口 | 不保证所有命令格式与密钥识别 |

## Target
- [x] T1: F07 现有候选与新来源并行、可取消、去重、隔离故障，保持两种界面。
- [x] T2: F02 自动识别并刷新 Node.js、pnpm、Git 和 Rust 项目候选。
- [x] T3: F01 本地个性化历史排序，支持关闭记录、隐私、过滤、保留和删除。

## Topic

- Schema: task-topic/v1
- Reference: self:feature-todo
- Repository: local
- Revision: 05ff0161a3816ea2838ced98697c14b2fc1bb7323057ebdeeb0d23cef33c0a36
- Applies: v0.4.0 智能补全
- Mode: implementation

## Result

- T1: providers.ts 从 App 订阅输入，AbortController 忽略旧响应，mergeProviders 在 state/index.ts 统一合并去重，保留已有生成器和面板。
- T2: smart_candidates 读取会话目录，project.rs 解析脚本、工作区、分支、远端与 Cargo，缓存两秒。git add 经 run_process 读取工作区。
- T3: 从 broker 的 history 事件到 History::record、ranked_history 和 accept_history；HistorySettings 调用 history_settings，覆盖记录、隐私、期限、过滤和删除。
- Review gate: Skipped — [no-subagent] 当前宿主没有独立只读 subagent 调度工具；仅适用于新增来源任务，不覆盖既有重连任务 Required。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 跨端异步数据、隐私与 SQLite 持久化
- Snapshot: snapshot:tasks/artifacts/beluga-completion-sources/evidence/e879bc232c5916e8e1e78bba11d4902d50c28d764b479840e2eb6f54f0ab1314.json#e879bc232c5916e8e1e78bba11d4902d50c28d764b479840e2eb6f54f0ab1314
- Evidence: T1–T3 静态链路及编译验证
- Task fingerprint: 720a0e1641069d0f9bd820b82820b8d29a1203937ae3332a2f0bb7389b6d0f01

## Verification

- Passed: 根与 autocomplete 的 TypeScript、cargo check --offline --locked -p beluga、Vite 临时输出构建和 diff --check 均通过；未运行测试和实机交互。
