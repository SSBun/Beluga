# 调整 Beluga 设置页分组和侧栏

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 20:03) |
| Kind | Task |

## Target
- [x] T1: 样式方案并入通用，智能历史成为独立侧栏页，已连接会话明细移至开发者页，保留原有设置和终端操作。

## Result

- T1: 样式名和选择状态首屏可见，历史管理独立，开发者页显示 Rex 会话名称、短 ID、工作目录和就绪状态，连接数与终端页一致。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 设置页分组调整，复用原组件。
- Snapshot: a4e7a29b4b5a4f7a8a16cb407bb01753fba060149dfd269d24679c537177b405
- Evidence: 开发窗口截图 /tmp/bg-settings.YXXRBO/，核对四页，保留现有状态刷新、终端名回退和历史操作。
- Result clarity: 用户已确认三处分组调整和保留项。
- Bounded impact: 开发者页复用只读终端查询、错误处理与版本检查。
- Low risk: 保存和安装回调未改，原有会话信息只在本地显示，改动可局部回退。
- Sufficient verification: 实际查看四页并比对 Rex 连接数及控件，类型检查通过。
- Task fingerprint: 63e598e46a48f04967047126e46eff11bf15d664cf23b2ea0e52f3cc6c7dcd72

## Verification

- Passed: pnpm check、git diff --check 通过，调整标题后重新核对通用页，未运行测试套件或修改用户设置。
