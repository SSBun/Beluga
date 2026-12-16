# F06.3 内置 TLDR 示例与复制

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 01:57) |
| Artifacts | [Artifacts](../artifacts/bundled-examples/) |
| Kind | Task |

## Plan

1. 固定 TLDR Pages 归档及摘要，提取英文通用与 macOS 示例，随包保存署名和许可。
2. 按页读取，准确匹配选项，保留占位符。复制仅允许当前内置示例，不触发终端输入。
3. 核对资源、两种样式、关闭与复制反馈，检查构建。

## Execution Log

上游版本 2535a2c6cf1e2fffd19cd03baaa86bc5dbd4db5e，页面许可 CC BY 4.0。归档中选项存在双括号别名语法，展示时选取匹配别名。使用现有预览开关。

已生成独立压缩页与索引，原生端依据页名和索引重新读取命令交给 pbcopy。窗口允许首次鼠标点击且保持不可聚焦。预览展示来源，界面反馈覆盖十种语言。

## Task Summary

内置 5,159 页、22,989 条英文示例，压缩数据 1,136,799 字节。支持选项别名和按条复制，关闭预览时不加载。维护说明与上游许可已保存。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用现有文档开关与页名，按需解压 | 仅通用及 macOS 英文页 |
| Stability | B | 编译和模拟点击成功失败、资源校验 | 未覆盖真实系统剪贴板和原生首击 |
| Completeness | A | 双样式、别名、占位符、关闭回退、上游署名已核对 | 未逐条人工审阅上游示例 |

## Target
- [x] T1: 两种预览离线显示匹配的 TLDR 示例，支持明确操作复制、不执行，遵守关闭设置并保留许可和来源。

## Result

- T1: 全量离线解压检查 5159 页 22989 条，许可与 Vite 输出一致。生产构建模拟 IPC，Classic 点击 --message 传 git-commit 索引 1 保留占位符，Modern --oneline 匹配 2 条，宽 292 无横向溢出，复制失败反馈、关闭隐藏通过。pnpm build、check、补全类型检查、Rust 离线构建和差异检查通过。未改系统剪贴板或安装。
- Review gate: Skipped — [no-subagent] 当前宿主无独立只读子代理调度工具
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 第三方内容再分发与原生剪贴板
- Snapshot: snapshot:tasks/artifacts/bundled-examples/evidence/d3a5d111130bf0f0bd250005b7e3598bca57a582c0b8a7e7636c0b7bbe1c0586.json#d3a5d111130bf0f0bd250005b7e3598bca57a582c0b8a7e7636c0b7bbe1c0586
- Evidence: T1 全量资源校验及模拟界面点击
- Task fingerprint: 579fde8cd3ab4fbf4199a6d966f13fb25228ab7f68a2b8ccf01002c5e8d6448f

## Verification

- Passed: 核对资源、许可、复制路径和双样式。原生剪贴板仅静态检查和编译。
