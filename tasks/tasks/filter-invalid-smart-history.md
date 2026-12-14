# 过滤智能历史中的空白候选和无效输入

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 19:41) |
| Kind | Task |

## Plan

只读统计既有历史，核对写入、查询与界面合并路径。保留原始记录和现场输入。

## Execution Log

- 只读查询发现 ls 尾部填充的 8 条记录有 5 种长度（124、136、155、317、381），对应截图的五个空白项。
- smart.rs 写入去尾空白，旧记录按去尾空格后的文本聚合，查询排除 127 和无新增内容项。providers.ts 限历史来源过滤空白后缀。未修改实际数据库。
- 对本机数据库以只读方式执行源码查询，ls 加空格返回零个历史候选，l 返回一个，无空白和重复。历史管理列表只有一个 ls。TypeScript 两项、Rust 锁定离线检查通过。

## Task Summary

修复历史候选中终端行尾填充导致的空项，保留路径候选及退出状态未知的记录。未运行项目测试，未观察实际面板。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 复用现有查询与候选入口 | 无数据迁移 |
| Stability | A | 只读查询与编译检查通过 | 未在终端交互验证 |
| Completeness | A | 复查截图对应数据及新记录路径 | 127 为命令未找到的惯用状态，不能识别所有拼写错误 |

## Target
- [x] T1: 修复 ls 加空格后出现空白历史候选的问题，过滤新旧无效历史，保留有效命令和路径补全。

## Result

- T1: 只读执行 smart.rs 当前 SQL，ls 后空格的五种空候选归零，管理页合并为一个 ls。退出码 127 排除，保留未知状态和其他非零值，前端过滤仅作用于历史。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 限定历史文本清理及候选过滤
- Snapshot: a8b14a167bf58e238f7e2cc32e1317465004ea14976f2dfa4a736e4636944c3e  -
- Evidence: 本机 SQLite 只读统计和原查询执行、静态路径核对与类型检查
- Result clarity: 仅过滤无效历史
- Bounded impact: 无历史迁移，不改终端输入或目录候选
- Low risk: 只在记录和展示时归一化，删除仍须用户操作
- Sufficient verification: 只读查询已核对五个空项，前后端检查通过
- Task fingerprint: aa50ef0e04b61df225c25c4986f5ebd0cd2a72abf91f98700a346de29b5af252

## Verification

- Passed: pnpm check、autocomplete tsc、cargo check --offline --locked -p beluga、git diff --check 通过。未运行测试。
