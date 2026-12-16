# 统一 Beluga 默认语言为英语

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-15 01:07) |
| Artifacts | [Artifacts](../artifacts/default-english/) |
| Kind | Task |

## Plan

统一前端初始语言、HTML 语言标记和原生设置读取的英语回退，保留有效设置。检查语言切换和默认启动。

## Execution Log

原前端按浏览器偏好选择语言。现统一以英语初始化，原生读取缺失或不支持的语言时返回 en，搜索面板复用同一结果。

## Task Summary

统一默认语言，保留手动选择，不修改已有设置文件。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | A | 移除系统语言推断 | 前后端均有初始值 |
| Stability | A | 验证内置英语、德语设置和切换中文 | 前端模拟 IPC |
| Completeness | A | 真实终端确认英文面板 | 未运行测试套件 |

## Target

- [x] T1: 未保存有效语言选择时应用和搜索面板默认使用英语，保留用户明确选择及语言切换。

## Result

- T1: 模拟中文浏览器下，未设置或无效设置显示 General，已保存德语显示 Allgemein，均可切换简体中文。隔离 HOME 启动实际应用及 PTY，Ctrl+R 显示英文。pnpm check、Vite、Rust 离线构建及差异检查通过。
- Review gate: Skipped — R1 小范围默认值变更，已核对前端及终端。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 仅调整默认语言和初始标记。
- Snapshot: snapshot:tasks/artifacts/default-english/evidence/c5a6963867b761addbb8530248d4436253729ab3f8c654211bd544eefd469e6a.json#c5a6963867b761addbb8530248d4436253729ab3f8c654211bd544eefd469e6a
- Evidence: T1 三种语言偏好验证与构建通过。
- Result clarity: 缺失或无效选择使用英语。
- Bounded impact: 只影响无有效设置的语言读取。
- Low risk: 无设置写入或迁移，保留显式选择。
- Sufficient verification: 模拟中文浏览器三种设置及真实终端面板已核对。
- Task fingerprint: 5a4e145f74611c3cf4f96c080b19e0e8315a1f0caab2cd74a53de6ff9f7fa61c

## Verification

- Passed: 中文系统偏好下默认英语，保留德语，切换简体中文成功。实际终端显示英语，构建通过。
