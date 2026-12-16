# 固定授权引导浮窗高度并使用真实应用图标

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 00:31) |
| Kind | Task |

## Target
- [x] T1: 授权引导浮窗固定高度，无需滚动，显示真实 Beluga 图标，保留拖放、状态和操作并适配十种语言。

## Result

- T1: 固定 380×410，彩色应用图标替代鲸尾占位。WebKit 里 10 种语言各 5 个状态均无滚动，展开详情仍保留步骤和操作。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 仅授权浮窗展示与尺寸。
- Snapshot: 2b804b935a0da1f5695b7253a0200108407576f8d4b92e34d2a6e70d3c5b65c8
- Evidence: 测量记录 /tmp/bgperm.TbWL6r/final，内容尺寸 380×410，按钮底边不超过 392，图片源宽度 256。
- Result clarity: 已确认固定高度、真实图标、保留授权操作。
- Bounded impact: 复用已有窗口定位常量和内置图标，不改指针事件和原生拖放路径。
- Low risk: 不改变权限和用户数据，样式局限于引导窗口。
- Sufficient verification: 临时 WebKit 窗口模拟授权状态，检查 50 次文档尺寸和按钮位置。未实际更改系统权限或拖放。
- Task fingerprint: c57ed65708dad7903920eeee2268ff13898c5453a031eeecafc053b19aabc000

## Verification

- Passed: pnpm check、cargo build --locked -p beluga --bins、Vite 构建、git diff --check 通过。未运行测试套件。
