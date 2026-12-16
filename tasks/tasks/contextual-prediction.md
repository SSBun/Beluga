# F11.2 上下文预测与基准测试

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 16:54) |
| Artifacts | [Artifacts](../artifacts/contextual-prediction/) |
| Kind | Task |

## Plan

1. 保存 F11.1 调试二进制，隔离 HOME，通过真实 broker 与 PTY 测量基线。
2. 在有界历史窗口内按项目、状态、前序、时效及反馈加权，保留最少出现次数和隐私断点。
3. 复跑同一组基准，记录原始结果、尾延迟和合成场景限制，复核接受与清除。

## Execution Log

已复制当前 F11.1 的 Beluga 和 beluga-term，基线 SHA-256 分别为 99ef384fc14a7a2ac07d249ec805a3ae818c0ae1e9425bb48f8aec9850524574、49a0c46572ccc56572ee3e86812a9108c9ab7992e8fdeaa49b9299139fcd9b05。使用统一的原生 socket 往返与 PTY 测量，避免仅计 SQL。

首轮探索发现合成前序记录写在目标行后方，已改为按真实顺序插入，重新测量两版。另发现无后继时旧版遍历全部同名行，增加 160 条来源上限。完成三种规模对比及百万条反序复测，保留四份原始输出。

## Task Summary

加入项目、成败、两步与三步匹配、30 天半衰期和实际执行反馈。接受未执行不增加权重。百万条反序复测无有效后继请求 P95 从 180.017 降至 0.695 毫秒，正常命中中位耗时增加 0.498 毫秒。详细口径见 docs/预测基准.md。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 保留同一历史及受限索引查询，新增单个反馈字段 | 手工权重 |
| Stability | B | 真实终端反馈、禁用、排除与删除验证，百万条反序复测 | 正常请求有额外开销，未测网络卷 |
| Completeness | A | T1 与 T2 原生测量和四份原始记录 | 合成场景不代表用户分布 |

## Target
- [x] T1: 引入项目、退出状态、多步上下文、时间衰减和反馈，保留隐私及插入安全。
- [x] T2: 隔离基准比较原版与新版的查询延迟、提示符延迟、命中率和覆盖率。

## Result

- T1: 隔离真实 zsh PTY 接受 echo bravo 后执行记录 1，改为 echo chosen 后记录 -1。关闭、排除和删除均未插入。合成案例覆盖项目、成败、二三步、时效与反馈。离线构建、zsh 语法、Rust 模块格式及差异检查通过。
- T2: 四份 jsonl 已独立复算，旧版 10/20/110，新版 70/80/110。1 万、10 万、100 万条真实 broker 和 PTY 测量，百万反序复测。无后继 P95 两轮均低于 0.7 ms，常规命中中位数增加约 0.4–0.5 ms。详见 docs/预测基准.md。
- Review gate: Skipped — [no-subagent] 宿主无独立只读子代理调度工具
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 终端时延、隐私与历史迁移
- Snapshot: snapshot:tasks/artifacts/contextual-prediction/evidence/8e18c0c8e9021fdaac4dfb832f357a8ce2722b5990e8f64ad1af46f86a82fd5d.json#8e18c0c8e9021fdaac4dfb832f357a8ce2722b5990e8f64ad1af46f86a82fd5d
- Evidence: T1 终端与 T2 基准
- Task fingerprint: ae9524b96567d614a2acb969529803f0f863b5729723bc1f7fdaab7bc0eb5997

## Verification

- Passed: 二进制摘要、反序复测与四份质量计数核对通过。
