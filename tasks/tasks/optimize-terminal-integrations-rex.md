# 优化终端集成页性能并支持 Rex

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-08 15:10) |
| Artifacts | [Artifacts](../artifacts/optimize-terminal-integrations-rex/) |
| Kind | Task |

## Scope

改善终端集成页响应并接入 Rex。保留已有终端、用户配置和权限边界；不运行测试套件，不创建 worktree。既有工作区修改保留。

## Plan

1. 核对真实终端标识、图标请求与状态调用链，保存修改前基线。
2. 分离安装信息检测和会话刷新，缓存小尺寸图标，接入 Rex。
3. 类型检查、构建及实际切页、刷新和 Rex 接入验证；自检后执行独立只读审查。

## Decisions

用户已确认完整 Task Target。系统权限由用户授予。Rex CLI 不在 PATH，但应用内置 CLI 可运行；使用已安装版本的指南。

## Execution Log

### 001 — 目标确认与初步调用链

用户确认性能优化与 Rex 完整集成。当前 app_status 每次调用 integration_status，重新查询应用路径并读取配置；fig 图标请求同步读取原尺寸 TIFF 后编码 PNG。工作区有此前未提交修改，本任务仅作必要增量。Rex bundle 为 com.superlogical.rex；真实会话标识尚待核对。

### 002 — 真实 Rex 标识与性能修改

内置 Rex CLI 创建专用核验会话并读回 TERM_PROGRAM=rex；bundle 实测为 com.superlogical.rex。终端枚举、Shell 路由、会话展示及打开入口接入 Rex。高频 app_status 不再包含终端扫描；terminal_status、配置操作、打开操作移到后台，前端在进入终端页、焦点恢复、重新检测或配置变化时刷新独立列表。图标协议异步执行，直接绘制 64×64 位图编码 PNG，缓存 128 路径/5 分钟。更新现有 UI 核验夹具以匹配新命令，未运行测试。

### 003 — 修改前观察与额外主线程负担

旧运行包仍来自改名前路径，界面显示组件缺失。切页核验脚本在 30 秒时限前完成三次往返，单次点击/读取可达数秒；调用时间包含驱动与 AX 遍历，不能当纯渲染耗时。采样再次观察主线程 app_status/integration_status 以及重复 set_visible/orderOut。候选循环已改为仅当面板此前可见时隐藏，避免空闲时每 80 毫秒重复发送原生隐藏操作。原始切页脚本输出与采样已保存 evidence。类型与 Rust 编译检查已通过；完整包及最新增量仍在构建，尚未完成运行验收。

### 004 — 实际验收与边界

最终包构建、本地签名和严格签名复查通过。后台图标基准输出四份 64×64 PNG，冷读约 2–62ms，缓存命中约 1–3µs。新版首次后台启动未绘制，调试读回 DOM/状态已就绪；切到前台后绘制和 AX 正常。四轮切页读回为 381/384/514/365ms，指标包含驱动开销，不能据不同条件旧包计算严格提升比。3秒刷新采样未再观察到 integration_status 或重复 orderOut。真实 Rex 安装、接入、命令执行、会话数量更新、移除后新会话回退、重新安装及打开入口均核验；.zshenv 哈希/权限保持，原三种启用项保留，最终新增 Rex 启用项。仅清理本轮专用 Rex 核验会话。当前辅助功能未授权，候选定位/选择/写回不作已验证声明。详细记录及限制见 evidence/验证记录.md。

## Task Summary

**终端状态与界面**：[src](../../src/) 和 [src-tauri/src](../../src-tauri/src/) 分离高频会话刷新与异步安装检测，配置和打开操作在后台执行，移除候选面板空闲重复隐藏；新增 Rex 枚举、真实程序标识与会话展示。

**图标读取**：[src-tauri/src](../../src-tauri/src/) 将 fig 协议改为后台处理，绘制小尺寸 PNG，增加有界且带有效期的缓存。

**文档与夹具**：[docs](../../docs/)、[README](../../README.md) 和 [tests](../../tests/) 同步支持范围、验证边界及现有界面夹具的新状态接口；未运行测试。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 复用现有 Tauri 后台任务、终端枚举和配置管理；只新增独立查询及有界图标缓存。 | 未识别需新增依赖或抽象的事项。 |
| Stability | A | 构建、类型、后台图标、真实安装/移除/回退与启动文件哈希验证通过；见验证记录。 | 未授权后的候选交互、原三终端真实候选、后台首次绘制条件未完整覆盖，不能作完整候选验收。 |
| Completeness | A | T1 切页/刷新及缓存证据、T2 Rex 识别/状态/集成操作均已取得；支持说明和限制已同步。 | 系统授权由用户本人执行，授权后的实际候选交互仍属明确披露的验证限制。 |

## Target
- [x] T1: 终端集成页使用缓存的小尺寸图标，频繁会话状态刷新不再重复执行终端安装检测，并有切页与刷新响应验证证据。
- [x] T2: Rex 纳入现有终端集成流程，具备相应的识别、状态展示和集成操作，保留既有终端与用户配置兼容性。

## Result

- T1: 当前源码与最终包见 evidence/checked-content.json；typecheck.log、build.log、icon-benchmark.log 和四份64×64 PNG、after-switch.json 四轮381/384/514/365ms、after-visible.sample.txt 证实切页及刷新路径；详细口径和后台启动绘制限制见 evidence/验证记录.md。未运行测试，不认定唯一根因或严格提升比。
- T2: Rex 实际 bundle/TERM_PROGRAM、四终端页面、安装/打开/移除/重新安装、真实zsh active=1与移除后新会话active为空、连接数量均见 evidence/rex-*.json 与 rex-*.txt。user-config-before/after-remove/final.json 证明 .zshenv 哈希和权限及原三个启用项保留；最终 Rex 支持已安装。权限仍未授予，候选定位/选择/写回未验证，详见验证记录。
- Review gate: Passed — 独立只读审查 round-01 Findings:none，无目标阻塞实现问题。主会话已在审查后运行 check-evidence 验证44文件快照及报告摘要，重新计算 checked-content.json 全10项源码/应用包SHA-256一致，关闭审查者要求的最终内容绑定核验。授权后候选交互及后台首次绘制仍保持披露限制。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Current
- Reason: 前后端异步状态拆分、原生后台图标绘制和缓存、新终端Shell接入及候选可见状态相互影响，需独立检查兼容、线程及隐藏分支。
- Snapshot: snapshot:tasks/artifacts/optimize-terminal-integrations-rex/evidence/6a95366b8e707e0df3d57761f06acc8710a5f90cab06f93ba2462b0257420411.json#6a95366b8e707e0df3d57761f06acc8710a5f90cab06f93ba2462b0257420411
- Evidence: T1/T2 Result 及 tasks/artifacts/optimize-terminal-integrations-rex/evidence/验证记录.md，当前源/包摘要 checked-content.json。
- Task fingerprint: 1116cb31a69d0f4b0e457fe58ce4a36a47b10f988b28a11a77d8d1b41540d6d6

## Review Reports

- Schema: task-review-reports/v1

| Round | Report | Snapshot | Outcome | SHA256 |
| --- | --- | --- | --- | --- |
| 01 | [Round 01](../artifacts/optimize-terminal-integrations-rex/reviews/round-01.md) | snapshot:tasks/artifacts/optimize-terminal-integrations-rex/evidence/6a95366b8e707e0df3d57761f06acc8710a5f90cab06f93ba2462b0257420411.json#6a95366b8e707e0df3d57761f06acc8710a5f90cab06f93ba2462b0257420411 | no blocking findings | 5ae88f856451757faad2c3293813b6a2cceef21a9288952c0f1465f0da78eb56 |

## Verification

- Passed: 独立审查后44文件快照与1份报告摘要校验通过，10项源码/应用包SHA-256保持；本地严格签名复查通过，git diff --check通过。当前实际进程42814的终端页重新检测成功，Terminal/iTerm2/Ghostty/Rex四行均显示已安装支持，无核验会话残留；最终四启用项存在，.zshenv与修改前字节/权限一致。Self Assessment与最终结果一致，无需修改。权限后的候选交互、后台冷启动首次绘制与长期性能仍按记录披露，未运行测试套件。
