# F05.2 高级历史搜索

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 00:58) |
| Artifacts | [Artifacts](../artifacts/advanced-history-search/) |
| Kind | Task |

## Plan

1. 为历史表增量增加收藏和耗时字段，以会话和执行标识关联命令结束事件。
2. 在服务端按策略、目录、日期、状态及收藏过滤，对非空查询排序，保留分页和选择校验。
3. 扩展终端键盘交互和十语提示，将已核验的命令送至片段草稿，用户确认后保存。
4. 用临时数据库、真实 PTY 和设置页检查交互与兼容性。

## Execution Log

现有历史只存秒级开始时间和退出状态，无法推算旧命令耗时。新字段默认未收藏、耗时未知。收藏按执行记录保存，随历史清除和到期删除。

终端使用 F2 至 F5 循环筛选，Ctrl+F 切换收藏，Ctrl+T 请求打开主窗口片段草稿。按匹配位置、连续性、历史采纳次数、收藏及目录得分，空查询按记录倒序。分页游标由得分与行号组成。新命令使用 zsh 时间戳和会话标识匹配结束事件。

## Task Summary

完成 F05.2。本地数据库新增三列，保留旧记录。历史转片段由用户选择触发词并显式保存。未安装、提交或修改实际历史库。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 复用原历史查询、工程根目录识别、片段编辑器和本地化资源 | 筛选采用固定预设 |
| Stability | B | 实际应用、临时旧结构 SQLite 和真实 zsh PTY 验证迁移、执行状态、收藏与分页 | 未压测超大历史库 |
| Completeness | B | 组合筛选、耗时、排名、草稿保存和编辑保护均有观察 | 前端事件使用模拟 IPC，未验证安装版整链路 |

## Target

- [x] T1: 增加项目、目录、日期、退出结果及收藏筛选，支持收藏、历史转片段、智能排序和耗时展示，保留隐私、会话隔离及仅插入行为。

## Result

- T1: 旧表升级后已有命令保留且耗时为空。真实 sleep 0.2 记录 210 ms 及退出码 0，false 记录退出码 1。git 前缀优先于 echo git，敏感和自定义排除项未显示。实际按键核对项目包含子目录、当前目录排除子目录、今天、成功及失败、收藏后重开和取消收藏。35 条同分命令跨页下移 24 次选中 page 10，回车后处于编辑行。Ctrl+T 退出搜索并保留原输入。Ego Lite 模拟 IPC 收到 echo 你好，未自动保存，再收到 git branch 后保留旧编辑，手动保存后打开下一条。十语 252 条文案、TypeScript、Vite、Rust 构建和检查、zsh 语法及差异检查通过。未运行项目测试或独立审查。
- Review gate: Skipped — [no-subagent] 当前宿主没有独立只读子代理调度工具，未执行独立审查。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 历史表变更、终端会话计时和跨窗口传递涉及数据一致性。
- Snapshot: snapshot:tasks/artifacts/advanced-history-search/evidence/4d8bc2c90ecef0b146863d9ca9bcd6d916ffc45e933116304fb1fbcc7c7f9440.json#4d8bc2c90ecef0b146863d9ca9bcd6d916ffc45e933116304fb1fbcc7c7f9440
- Evidence: 实际 PTY、旧库迁移、分页和模拟 IPC 证据见 T1。
- Task fingerprint: fed47317c9a7d632cdf7042392a12446f279517f84dfcb438a99061b4ae45ba4

## Verification

- Passed: Rust 构建与检查、Vite、十语类型检查、zsh、差异检查通过，核对临时历史库与 PTY 实际输出，模拟前端草稿保护。
