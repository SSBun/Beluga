# 调整设置侧边栏顺序

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 01:45) |
| Artifacts | [Artifacts](../artifacts/reorder-settings-tabs/) |
| Kind | Task |

## Target
- [x] T1: 将使用统计移至命令片段之后，保留其余入口和功能。

## Result

- T1: 使用统计已由第二位移至第四位，紧随命令片段。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 单行排序调整
- Snapshot: snapshot:tasks/artifacts/reorder-settings-tabs/evidence/a095e67af0d7c549f6197deca69e3a1867569aff500b3bf6396099ac50bac9a2.json#a095e67af0d7c549f6197deca69e3a1867569aff500b3bf6396099ac50bac9a2
- Evidence: 核对 pages.map 和按 ID 选择逻辑
- Result clarity: 八项顺序明确
- Bounded impact: 仅设置导航顺序
- Low risk: 按 ID 选择页面，不依赖索引
- Sufficient verification: 移动前副本与仅重排一行的结果逐字一致，pnpm check 通过
- Task fingerprint: ba7ab375f965e59a831daef259a822dcb4840319213caf49bf829f3f81a25ed1

## Verification

- Passed: 逐字比对、类型和翻译检查、git diff --check 通过
