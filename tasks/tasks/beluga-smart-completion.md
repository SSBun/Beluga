# 实现 Beluga v0.4.0 智能补全

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-14 17:30) |
| Kind | Queue |

## Scope

实现确认的四项功能，保留现有改动，不发布。已有 reconnect-terminal-sessions 等待独立复核，作为集成前置条件。

## Plan

1. beluga-session-status 使用现有会话数据展示状态。
2. beluga-completion-sources 在同一候选链路整合 F07、F02 和 F01。
3. 集成时复核 reconnect-terminal-sessions、断线恢复及两种样式。当前宿主无独立只读审查工具，无法通过必需的 R2 审查。

## Execution Log

- 两个子任务已完成。核对现有代理恢复循环、broker 会话快照和补全面板来源，前端产物包含新命令。新增来源任务按宿主能力记录 no-subagent，未独立审查。原有 reconnect-terminal-sessions 的 Required 仍有效。
- 工作区有并行改动，未覆盖或回滚其他改动。两套 TypeScript 检查、Rust 离线锁定编译、Vite 构建和差异空白检查通过。未运行测试、实际断线场景或 P95 测量。

## Block

- Reason: F03 依赖的 reconnect-terminal-sessions 仍为 Blocked 且已有 Required 审查义务，当前宿主无法调度独立只读 Reviewer。不能将已有义务改为跳过。
- Unblock when: 提供独立只读 Reviewer 后复核当前重连快照，完成原任务审查和修复，再核对集成版本的断线恢复、会话隔离及两种面板体验。

## Target

- [ ] T1: 集成 F03 会话重连、F07 内部补全源、F02 项目上下文和 F01 本地智能历史与隐私设置，保持终端输入和既有补全可用。

## Children

1. [在终端设置显示各连接会话的状态](beluga-session-status.md)
2. [整合内部补全源与项目历史排序](beluga-completion-sources.md)

## Topic

- Schema: task-topic/v1
- Reference: self:feature-todo
- Repository: local
- Revision: 05ff0161a3816ea2838ced98697c14b2fc1bb7323057ebdeeb0d23cef33c0a36
- Applies: v0.4.0 智能补全
- Mode: implementation
