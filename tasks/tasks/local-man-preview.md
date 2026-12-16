# F06.2 本地手册补充说明

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 01:49) |
| Artifacts | [Artifacts](../artifacts/local-man-preview/) |
| Kind | Task |

## Plan

1. 限制手册来源与页名，异步渲染并缓存，匹配独立选项和行内说明。
2. 在共用预览中延迟查询，切换时隔离旧响应。核对本机 Git 和系统手册、构建与回退。

## Execution Log

本机具备 mandoc、系统和开发者工具手册。git-commit 的选项说明位于下一行，ls 的说明和选项同一行。使用固定目录与渲染程序，避免 shell、分页器和用户输入的命令执行。

真实手册读取发现短说明重复，修正迭代位置。重新检查 git-log --oneline 仅出现一次。预览延迟 180 毫秒，按页名和选项隔离异步结果，缓存最多 12 页。

## Task Summary

Classic 与 Modern 通过本地桥接补充第 1 节手册说明。只支持固定目录下未压缩的 .1 文件。关闭文档预览停止新查询，保留内置说明回退。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 共用预览组件和原有开关 | 仅支持常见手册排版 |
| Stability | B | 限时、限量、拒绝路径输入，模拟慢响应无覆盖 | 未安装验证 |
| Completeness | B | Git 和 ls 真实输出、模拟桥接双样式与关闭已核对 | 不覆盖压缩文件与自定义 MANPATH |

## Target
- [x] T1: 两种面板异步读取并缓存本地手册，仅显示匹配的说明，关闭预览时停用，失败保留内置文档。

## Result

- T1: 独立编译当前 Rust 模块读取 git-commit、--amend、--message、git-log --oneline、ls -l，缺项和 ../ls 无结果，重复读取 --amend 89 微秒。Ego Lite 模拟 IPC 延迟 600ms 的旧结果未覆盖当前选项，双样式显示 git-commit(1)，关闭后请求数保持 2。pnpm build、pnpm check、补全类型检查、Rust 离线构建、差异检查通过。未安装实测。
- Review gate: Skipped — [no-subagent] 当前宿主未提供独立只读子代理调度工具
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 异步原生进程与预览桥接
- Snapshot: snapshot:tasks/artifacts/local-man-preview/evidence/269a1f4b8acedabe482f966e2402b5f41a956699b2e7a2c74d16e77acdd3a53c.json#269a1f4b8acedabe482f966e2402b5f41a956699b2e7a2c74d16e77acdd3a53c
- Evidence: T1 实机手册读取与模拟 IPC 验证
- Task fingerprint: 7f81fba8da9dfbfeaf09f3bebad2b5ddc6a605bfd242242fa8234fcc91552e34

## Verification

- Passed: 实际手册、缓存、模拟切换与关闭、前后端构建均通过。
