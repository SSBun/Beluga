# 移除菜单栏自动补全开关的蓝色外圈

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-12 11:13) |
| Kind | Task |

## Target
- [x] T1: 菜单栏自动补全开关获得焦点时不再显示蓝色外圈，开启状态仍以蓝色开关表示，键盘焦点可辨识。

## Plan

定位菜单栏开关的焦点样式，局部调整并对比修改前后的 WebKit 计算样式，再检查类型和前端构建。

## Execution Log

### 001 — 定位与修正

用户确认去掉截图里的蓝色外圈。菜单栏以 React 渲染 `.status-popover .switch`，开关继承全局按钮的蓝色 `:focus-visible` 描边。本次让该开关在焦点可见时用滑块内的深色小点提示焦点。

### 002 — 样式与构建核对

在 macOS WKWebView 中用同等特异性的类模拟焦点可见，修改前两种开关状态都有蓝边，修改后都无外边且在滑块内出现提示点。开关轨道颜色、未聚焦样式、其他菜单按钮和设置页开关的样式一致。前端构建成功，构建产物的样式与修改后的源码观测一致。类型检查通过。未在已运行的 Beluga 中实按 Tab，未运行测试套件。

## Task Summary

**菜单栏界面** [src](../../src/) 中的 `style.css` 将状态菜单开关的蓝色外圈改为滑块内的焦点提示点。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| 简洁性 | S | 两条局部 CSS 规则复用现有开关结构和焦点状态。 | 当前改动限于视觉样式。 |
| 稳定性 | A | WKWebView 对比开启和关闭两种状态，以及其他按钮的计算样式。构建与类型检查通过。 | 使用模拟焦点状态，实际应用中的 Tab 投递未实测。 |
| 完整性 | A | 两种焦点状态均无蓝边，开关颜色仍表示状态，焦点提示点可辨识。 | 观察来自独立 WKWebView，未检查已运行应用的实机截图。 |

## Result

- T1: macOS WKWebView 模拟焦点可见时，菜单栏开关开启和关闭均为 outline:none，轨道颜色不变，滑块内显示深色焦点点。其他菜单按钮与设置页开关的计算样式一致。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 局限于菜单栏开关焦点外观，前端样式比对和构建均通过。
- Snapshot: base:2250f84; src/style.css SHA-256 b97315668f088de8df55abd64071ac29010988275e2bb0af16729da52e9c7651
- Evidence: 同一 WKWebView 环境前后比对计算样式，构建产物复核相同，pnpm check 与 Vite 构建通过。
- Result clarity: 去掉菜单栏自动补全开关的蓝色外圈，以滑块内焦点点保留辨识。
- Bounded impact: 选择器限定状态菜单开关，其他控件样式、状态和交互处理保持原样。
- Low risk: 可逆局部样式调整，无数据或权限变更。
- Sufficient verification: WebKit 模拟焦点可见，直接比对两种状态、相邻控件及构建产物。
- Task fingerprint: f8df7a76597975f6e93ec9b437b9d342718e33a557750011f02485d9e37668c4

## Verification

- Passed: 最终 CSS 校验和与已检查版本匹配，git diff --check 通过，构建产物样式一致。未在运行中的桌面应用实按 Tab，未运行测试套件。
