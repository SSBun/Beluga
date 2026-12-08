# 排查终端集成页卡顿原因

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-08 14:09) |
| Artifacts | [Artifacts](../artifacts/diagnose-terminal-tab-freeze/) |
| Kind | Task |

## Target
- [x] T1: 追踪切换终端集成页的当前调用链，结合可用运行证据说明卡顿原因、确定性和验证限制。

## Scope

仅排查并回答用户「why does the page freeze when I switch tab to the 终端集成」。本轮不修改产品代码、不重启应用、不改变系统权限或终端支持，不运行单元测试。与更名任务区分，既有未提交产品改动保持原样。

## Plan

1. 追踪当前设置入口、终端图标请求与状态刷新路径。
2. 对实际 Beluga 进程采样，切换通用与终端集成页并核对响应。
3. 区分已证实的同步调用与尚未捕获的冻结原因，回答诊断边界。

## Decisions

当前请求是原因调查，采用只读探索；没有把问题解释为已授权实施修复。运行应用为原任务最终包 PID 91718，主窗口 85234。

## Execution Log

### 001 — 当前入口和采样

确认 src/App.tsx 的页签只执行 setPage，终端页条件渲染三个 fig://icon 路径。src-tauri/src/app.rs 的同步 URI handler 调用 platform::file_icon；后者经 NSWorkspace 取图标，直接 TIFFRepresentation 与 PNG 编码，无本地缓存，也未先按显示尺寸缩小。源路径证明进入终端页增加了同步图标工作，但不证明本次用户冻结一定由它造成。

app_status 为同步 Tauri 命令，每次同时做 integration_status。前端每1500ms、focus、visibility 和会话事件都会刷新；后端重复查询三个应用路径和磁盘配置，没有分离静态终端信息与动态会话信息。采样确实观察到 app_status/integration_status 在主线程，但未捕获长时间阻塞于这些函数。

针对实际进程先采样3秒，再切回通用页后并行采样5秒并点击终端集成。AX 在点击后1062ms观察到「支持的终端」；该时长包含驱动等待与AX读取，不作为纯页面渲染耗时。两次均未复现持续冻结，当前仍能响应。采样文件 /tmp/beluga-terminal-freeze.sample.txt 与 /tmp/beluga-terminal-switch.sample.txt 为临时诊断输出。第二份中 IconServices 栈属于 AX 检查原生菜单，不是 file_icon，不能拿它证明图标请求卡住。首份还观察到 main thread 的 set_visible/orderOut；app.rs 每80ms在候选不可见时仍调用 panel.hide，是额外界面负担，不能单独解释特定页签冻结。

### 002 — 结论边界

最相关的候选是终端页独有的同步图标读取/转码；全局重复终端检测和无效隐藏调用增加主线程负担。尚无捕获冻结现场的栈，因此只能报告具体性能隐患及修复方向，不能声称唯一根因已确认或已修复。上一轮更名验证检查了页面内容与按钮，没有测切换延迟，不能据其「界面验证通过」推断无卡顿。

## Task Summary

没有修改产品组件；本次仅进行源码追踪、进程采样和目标窗口页签核对。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 只读追踪实际入口，使用已有 sample 和 cua-driver，不引入代码改动或依赖。 | 临时采样文件不作为长期可恢复的产品交付。 |
| Stability | A | 调用链与两个实际采样交叉核对，明确排除将 AX 菜单 IconServices 栈误归为产品取图标。 | 未复现持续冻结，不能确认唯一根因；结论只覆盖已见风险。 |
| Completeness | S | 已回答同步图标与状态检测的因果候选、当前证据与修复方向，并保留不确定性。 | 未实施或验证修复，需后续用户授权；未运行测试。 |

## Result

- T1: 已追踪当前入口：切页新增 fig://icon 同步 NSWorkspace/TIFF/PNG 转换；全局 app_status 每1500ms及事件触发同步终端查询。实际PID91718两次采样与页签核对未复现持续冻结，不能确认唯一根因；记录了采样中的无效窗口隐藏及 AX 菜单图标栈边界。未改产品代码或运行测试。
- Review gate: Skipped — R0只读调查，无独立审查义务；结论保留未复现冻结的限制。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R0
- State: Current
- Reason: 仅交付有确定性边界的只读调查结论，没有请求交付物文件改动。
- Snapshot: snapshot:tasks/artifacts/diagnose-terminal-tab-freeze/evidence/bd5efcb727517b1f408814181f6f8531c42dd66bc2e40b46bdaa49555fb9faae.json#bd5efcb727517b1f408814181f6f8531c42dd66bc2e40b46bdaa49555fb9faae
- Evidence: 任务Execution Log 001–002：实际调用链、两个进程采样和切页核对。
- Task fingerprint: a559e37c01548fb9661659123c3ff01a0492b442b9817e927a5c72be8e9ad041

## Verification

- Passed: 最终核对源码路径、现有运行包身份与采样归属，区分已见同步性能风险和未确认冻结根因；没有产品改动或测试执行。
