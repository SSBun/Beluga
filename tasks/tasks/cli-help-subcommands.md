# 解析自定义 CLI 子命令

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 13:43) |
| Artifacts | [Artifacts](../artifacts/cli-help-subcommands/) |
| Kind | Task |

## Plan

1. 从帮助分区识别命令名和说明，兼容旧数据并保留已读取的子树。
2. 设置中按需读取已登记路径，使用现有进程管理器。将树转换为补全规格并保留内置优先。
3. 用截图转录内容、嵌套帮助样例和生产构建检查解析、候选和设置。

## Execution Log

截图含 3 组选项及 14 个 Commands 条目。旧解析器跳过所有非短横线开头的行，补全桥接也只转发 flags。用户未授权自动遍历 CLI，采用逐条手动读取。

原生解析截图转录内容得到 14 个子命令、3 组选项。手动读取按已登记路径校验，刷新保留同名子树。ego-browser 返回 Not allowed，已关闭任务空间，改用独立打包的实际候选函数与 jsdom 模拟 IPC。

## Task Summary

支持命令列表、嵌套帮助、说明与前缀过滤。旧数据默认空子树，需手动刷新。按需读取不自动遍历，最多八层。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用现有静态规格与受控读取 | 仅识别常见英文分区标题 |
| Stability | B | 子树保留、参数路径校验、构建通过 | 未安装实测 |
| Completeness | A | 截图全部条目、选项和模拟嵌套路径验证 | 未执行用户 CLI，未检查像素布局 |

## Target
- [x] T1: 解析截图中的 Commands 列表，保存并补全子命令及说明，支持手动读取嵌套帮助，保留旧选项和输入不执行的边界。

## Result

- T1: 独立编译原生解析模块读取截图转录 14 个子命令与 3 组选项。实际解析与过滤函数验证 ma、bu、gen-、-p dir bu、--pr 以及模拟 config sh、build --t。jsdom 简中德语点击提交 config 和 show 两个独立参数。pnpm build/check、十语 292 条、两包类型检查、离线原生构建、格式与差异检查通过。未运行真实用户 CLI。
- Review gate: Skipped — [no-subagent] 当前宿主无独立只读子代理调度工具
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 子命令参数和嵌套数据结构
- Snapshot: snapshot:tasks/artifacts/cli-help-subcommands/evidence/900442fe71968974ed7c109a022d00fe8bcb1b0574bfbf7d616f71dc551ef729.json#900442fe71968974ed7c109a022d00fe8bcb1b0574bfbf7d616f71dc551ef729
- Evidence: T1 截图解析、候选过滤与设置交互
- Task fingerprint: fafd6381cb9406edf49d762d062263783c2a0bd08b7cd339e64df2726e118572

## Verification

- Passed: 原生解析和候选、设置模拟与构建通过。
