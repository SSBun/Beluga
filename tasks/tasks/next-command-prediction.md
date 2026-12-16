# F11.1 本地下一条命令预测

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 16:44) |
| Artifacts | [Artifacts](../artifacts/next-command-prediction/) |
| Kind | Task |

## Plan

1. 用 zsh 执行时间戳标记真实相邻命令，SQLite 只保存关联，不复制命令。按相同会话连接，过滤失效或禁用记录。
2. 复用 context 消息传回预测，空提示符展示；Ctrl+X n 再次校验后插入。历史设置提供开关和独立重置。
3. 隔离 HOME 与真实 PTY 检查学习、隐私断点、插入和失败回退，核对多语言与构建。

## Execution Log

现有历史在写入前过滤敏感行，直接按 rowid 相邻会跨越缺失执行。只从新集成的执行时间戳开始学习，至少三次且占比不低于 70%。保留原有 Ctrl+X Ctrl+N 快捷键。

隔离 HOME 的原生程序、beluga-term 和 zsh PTY 观察到第 3 次有效转移后出现建议，Ctrl+X n 返回 echo bravo|10|main。排除命令断链、开关关闭、删除后再次校验、重置保留 7 行和编辑后拒绝旧建议均符合预期。jsdom 模拟 IPC 核对中文与德语的开关和重置二次确认。

## Task Summary

默认启用，从新会话开始学习。仅使用经同会话执行时间戳确认的相邻命令对，最近 100 对中至少出现 3 次且占比达到 70% 才提示。沿用隐私及保留策略，重置不删除历史。保留用户已占用的组合键。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 仅增加历史关联字段和索引，不存额外命令副本 | 旧数据不回填 |
| Stability | B | 实际 PTY 观察接受、取消、排除、关闭及过期建议 | 未覆盖所有 ZLE 插件与大量历史 |
| Completeness | A | 空提示符、阈值、插入、开关和重置均已核对 | 设置页为模拟桥接，重置 SQL 在隔离库验证 |

## Target
- [x] T1: 从本地同会话历史学习命令顺序，在空提示符提供高置信度预测，可关闭与重置，遵守隐私和会话边界，选中仅插入。

## Result

- T1: 当前工作树离线原生构建及隔离 PTY 验证 3 次 echo alpha 到 echo bravo，接受后 echo bravo|10|main；排除、禁用、删除、直接运行重置 SQL 和编辑后均为 |0|main，重置保留 7 行。jsdom 中德设置开关和二次确认通过。pnpm build/check、十语 297 条、zsh -n 和 git diff --check 通过。无安装或大库验证。
- Review gate: Skipped — [no-subagent] 当前宿主未提供独立只读子代理调度工具
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 终端编辑与历史隐私及数据库迁移
- Snapshot: snapshot:tasks/artifacts/next-command-prediction/evidence/28069d8232c091f8bc7f995de6ac94233b6ce758cb379169926bcce9a6a96d01.json#28069d8232c091f8bc7f995de6ac94233b6ce758cb379169926bcce9a6a96d01
- Evidence: T1 隔离 PTY、SQLite、设置交互和构建
- Task fingerprint: 970ee19ee0e3279227b7001bb9fc82f80ca6c887fb4c487c57aa131037cc5dc1

## Verification

- Passed: 真实 PTY、隔离历史、设置模拟及构建核对通过。
