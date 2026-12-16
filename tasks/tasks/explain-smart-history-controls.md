# 补充智能历史控件说明

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 23:07) |
| Kind | Task |

## Target
- [x] T1: 为三个开关添加行内说明，并在下方解释隐私模式的范围，不改设置行为。

## Result

- T1: 三个开关下方显示说明，底部以 git 举例并说明 Shell 历史独立。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 仅增加中英文说明及辅助功能关联。
- Snapshot: a5c42fdcbbc32c769ea153e1267f20c67f5fce176d3ea14b7e39c8c8fab6e23f
- Evidence: 实际截图 /tmp/bg-history.VJz0tL/history.png，开关与说明通过 aria-describedby 关联。
- Result clarity: 已确认三项说明和底部提示。
- Bounded impact: 仅历史设置组件和局部样式，保留保存回调。
- Low risk: 无数据或隐私策略变更，文字与现有记录、推荐条件一致。
- Sufficient verification: 核对 smart.rs 和 940×690 实际中文窗口，文字均可见。
- Task fingerprint: a36bb33df884e2d118413ce593b023ac190608c55f3326aa41d61564209303aa

## Verification

- Passed: pnpm check 和 git diff --check 通过，未运行自动化测试。
