# 展示 Beluga 补全使用统计和节省输入量

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 01:31) |
| Artifacts | [Artifacts](../artifacts/usage-statistics/) |
| Kind | Task |

## Target
- [x] T1: 添加本地使用统计页，展示补全次数、节省输入字符数、来源与趋势。
- [x] T2: 仅记录汇总数据，支持隐私模式、暂停和清空，适配十种语言。

## Result

- T1: 独立 HOME 的 Rex 实测见 /tmp/bgstats.zt1pQf/combined.log 和 again.log。片段两次 18 字符、历史一次 6 字符、目录一次 8 字符、命令一次 2 字符。stats-small.png 为隔离示例数据下的实际设置页。
- T2: 十种语言各 271 条通过检查。实际设置页暂停后 Rex 收到 insert 未写入，恢复后计数。最终构建清空后 daily 行数为零。隐私状态显示和原生双重判断已核对，隐私模式的 Rex 样本未捕获 Beluga 插入，不能单独证明拦截。
- Review gate: Skipped — [no-subagent] 当前工具仅提供 csl_review_config，没有独立只读子代理执行器。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 跨终端协议、持久化和隐私开关
- Snapshot: snapshot:tasks/artifacts/usage-statistics/evidence/1cc107ac30969ddb55ec1b8823b07b27e138b50e827218b645d2c9e5ec7b4cb8.json#1cc107ac30969ddb55ec1b8823b07b27e138b50e827218b645d2c9e5ec7b4cb8
- Evidence: 真实 Rex 四类来源、设置界面及数据库检查，构建日志 /tmp/bgstats.zt1pQf/checks
- Task fingerprint: 49f421ba44a332190cd4cdd2f904835e9826e5d6047fbb6b4dfeab02c5322d89

## Verification

- Passed: Rust 构建、两套 TypeScript 检查、Vite 构建、十语言校验、git diff --check、真实 Rex 和隔离设置窗口验证完成。未运行单元测试，隐私模式空记录样本未证明由 Beluga 插入。
