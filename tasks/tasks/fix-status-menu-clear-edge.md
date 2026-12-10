# 移除状态浮动菜单的半透明外沿

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-08 22:06) |
| Artifacts | [Artifacts](../artifacts/fix-status-menu-clear-edge/) |
| Kind | Task |

## Alignment

用户用截图明确要求移除菜单面板的半透明外沿、保持清晰边缘。本轮仅为 L1 局部外观修正，按明确要求直接执行。原 add-beluga-menu-bar 的 R2 Required 与 Blocked 状态保留；本任务不验收或替代原功能审查。

## Plan

1. 将面板改为实色背景，移除外部透明留白、描边和CSS投影，关闭该窗口的系统投影。
2. 检查实际应用内计算样式与原生窗口属性，核对新版截图及类型、构建、签名。

## Execution Log

原样式有5px外部留白、98%不透明背景、1px半透明描边和CSS投影，原生窗口同时开启系统投影。仅替换该CSS规则与shadow布尔值，保留12px圆角和既有键盘焦点提示。修改前用户截图保存在before-reference.png，精确规则差异见delta.json。

旧进程26045通过原生应用菜单正常退出后才重建。pnpm check与完整Tauri应用构建通过，签名后启动新版进程34158。原生窗口4949经实际菜单栏左键打开，见clear-edge.png。通过调试器只读检查该实际窗口：hasShadow=false；WebView内计算样式为margin=0、height=240px、background=rgb(27,27,29)、borderWidth=0、boxShadow=none、borderRadius=12px；菜单标签和3px focus-visible规则保留。调试器均已detach。

未运行测试套件。只对局部外观及相关应用构建进行核验，不将本轮结果作为原菜单功能R2审查结论。源/包及实际证据身份见verified.json。

## Task Summary

[src/style.css](../../src/style.css) 移除透明外沿、描边、CSS阴影及背景透底；[status_menu.rs](../../src-tauri/src/status_menu.rs) 关闭原生系统投影。[实际截图](../artifacts/fix-status-menu-clear-edge/evidence/clear-edge.png) 显示边缘清晰、圆角保留。

## Self Assessment

| Dimension | Grade | Evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 单条既有CSS规则及一个原生shadow布尔值。 | 无新增逻辑或抽象。 |
| Stability | A | 真实计算样式、原生hasShadow、实际左键打开截图及类型/构建/签名核验。 | 未运行测试套件；原功能任务审查仍Required。 |
| Completeness | S | 用户标注外沿对应的透明留白、双重投影、描边和背景透底均移除，圆角及焦点提示保留。 | 不替代原功能任务的整体验收。 |

## Target
- [x] T1: 浮动菜单移除透明外沿、描边和外投影，面板不透底且保留圆角。
- [x] T2: 保留现有菜单内容、快捷开关和键盘焦点提示，并核对样式与构建结果。

## Result

- T1: 当前实际样式margin0、实色背景、border0、boxShadow none、圆角12px；原生hasShadow=false；clear-edge.png显示外沿移除。
- T2: 实际四项菜单标签和3px focus-visible规则保留，真实左键打开；类型、完整构建、签名和后台probe0通过。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 只改既有CSS规则及原生投影布尔值；原功能任务R2 Required保留。
- Snapshot: snapshot:tasks/artifacts/fix-status-menu-clear-edge/evidence/ad37f596f74b1e00a8106e1e841d4b68c5eb767ecabc6823c24d628694907a57.json#ad37f596f74b1e00a8106e1e841d4b68c5eb767ecabc6823c24d628694907a57
- Evidence: computed-style.json、native-shadow.log、delta.json、clear-edge.png、verified.json和app-build.log。
- Result clarity: 截图外沿对应透明留白、描边和投影，当前实测全部移除。
- Bounded impact: 仅影响状态菜单外观，操作、权限和持久化保持原样。
- Low risk: 可逆局部外观修改，无数据变更，圆角和焦点提示保留。
- Sufficient verification: 真实样式、原生属性、截图、类型/构建/签名和probe通过；未运行测试套件。
- Task fingerprint: d890e088b74a7aaf4de00f63bf2b378d93a8bc775dc8197d0f1c34fdc134bd49

## Verification

- Passed: 当前源码与包摘要已保存并核对，进程34158及窗口4949实测；相对原快照只有指定两处变化。
