# 按SOP新增About页GitHub Star徽章

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-12 22:59) |
| Artifacts | [Artifacts](../artifacts/add-about-github-star-badge/) |
| Kind | Task |

## Scope

按用户指定的About GitHub/Star SOP实施当前Beluga About页组件。使用origin核实的https://github.com/SSBun/Beluga；整块单链接，GitHub/Star两个视觉分段。保留版本、更新入口、现有设置和输入安全改动，不改SOP文档，不引入第三方组件库，不请求令牌或自动加星。

## Plan

1. 复用当前About标题组，在版本下方加入紧凑分段链接；采用官方Primer GitHub标志和实心星形，保留MIT许可。
2. 增加仅主设置窗口可用的固定仓库打开命令，浏览器预览使用标准链接，补齐十语言帮助及无障碍名称。
3. 检查深浅色、对比度、最窄窗口和放大字体；实际核对键盘、左右区域和系统浏览器打开行为，编译但不运行测试套件。

## Decisions

用户直接要求遵循SOP，所有必要参数及目的地已由SOP、现有布局和origin确定，采用最小确定性实现。整个徽章一个焦点、一个HTTPS仓库目的地，Star为支持提示。原有工作区大量未提交改动保留；TypeScript/Rust无对应code-style语言引用，沿用现有文件风格，仅改所需区域。

## Execution Log

### 001 — SOP与入口核对

已读完整SOP及Seahorse参考图，忽略参考标注框和外部卡片。About在src/App.tsx，样式在src/style.css，语言目录含十种语言；没有既有外链命令。使用已有Tauri invoke＋主窗口验证风格实现固定URL外链，不新增任意URL能力。检测到用户现有开发进程，不主动启动第二个原生实例。官方Primer两SVG与LICENSE已下载并核对来源。

### 002 — 实现与原生核对

版本下方加入单a链接的两段徽章；新增固定HTTPS仓库打开命令并限制主设置窗口调用，5s超时；十语言帮助键和官方资产许可完整。原生第一次观察发现SVG数据URL未加引号导致图标变方块，按已有ModernIcon的引用方式修复后原生截图确认GitHub/星形正确。原生AX只有一个链接和中文名称；实际调用固定仓库命令返回成功，临时诊断标记已移除。HTTP检查目标仓库200。最窄760px原生窗口独立几何回读及截图通过，已恢复原940×690位置尺寸。

### 003 — 键盘与视觉矩阵

实际React组件浏览器模拟原生IPC，Tab后焦点落在唯一链接，3px焦点框可见；Enter、GitHub段、Star段各产生一次相同固定命令，无子焦点控件，两图标aria-hidden。深浅色模拟背景、增强对比度、24px字体和200%缩放检查文字完整；12px/14px/11px/6px圆角/1px接缝符合SOP。浏览器viewport设置未实际变为760（观测仍2022），因此不将其场景名称当作最窄视口证明，最窄条件使用上条真实原生回读。根类型、前端构建、cargo check通过；许可已验证随dist发布。未运行测试套件、未修改全局对比度或键盘设置，未执行加星或请求GitHub令牌。

### 004 — 最终源码与清理

最终组件已移除诊断标记，根TypeScript、前端完整构建、补丁空白检查再次通过；Rust编译通过且命令源码未再改动。构建产物中的MIT许可与源文件相同。原生窗口已恢复原几何，浏览器预览空间和本轮Cua会话已结束，不关闭用户应用。进入有界About改动的R1评估，不把本次完成视为输入安全任务的独立验收。

## Task Summary

**About页面**（[src](../../src/)）：增加版本下方居中的GitHub/Star单链接、克制分段视觉、可见键盘焦点和十语言帮助；保持原更新及Finder入口。原生打开失败使用现有本地化错误反馈。

**原生仓库入口**（[src-tauri/src](../../src-tauri/src/)）：新增仅主设置窗口调用的固定仓库URL打开命令，异步调用系统浏览器并限制等待时间，没有任意URL参数或额外权限。

**图标与许可**（[项目图标](../../src/assets/github/)及[分发许可](../../public/licenses/)）：使用官方Primer GitHub标志与实心星形，按14px/11px显示并保留MIT许可，构建输出包含许可文件。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| 简洁性（Simplicity） | S | 一个语义链接、两个装饰分段，复用现有语言/错误反馈和主窗口校验，使用标准系统打开方式，无新增运行依赖。 | 浏览器预览与原生打开分支按环境区分，仓库地址前后端保持同一固定值。 |
| 稳定性（Stability） | A | 原生界面、AX链接、成功打开命令、真实760px窗口，浏览器键盘/左右点击与色彩字体矩阵，加上类型/构建/原生编译均已验证。 | 浅色/增强对比度和放大字体使用浏览器模拟；没有修改系统设置。原生网络页加载由默认浏览器负责，另行HTTP检查200。未运行测试套件。 |
| 完整性（Completeness） | S | 外观、布局、官方资源、许可、单链接、明确目的地、十语言帮助与焦点及相应SOP条件均有证据。 | 本任务只认证About入口，不代表此前输入安全任务或应用整体浅色主题通过验收。 |

## Target
- [x] T1: About版本下方显示居中的GitHub/Star相连分段徽章，比例、留白、单条接缝和轻微次级背景符合SOP，不压过应用名称。
- [x] T2: 整块是一处链接和键盘焦点，左右及键盘打开已核实的Beluga仓库；帮助与无障碍名称本地化，装饰图标不重复朗读，明暗/高对比度及最窄布局清楚，不执行自动加星。

## Result

- T1: 原生About截图和760px真实窗口回读确认版本下方居中徽章、14px/11px官方图标、12px文字、6px圆角与单条1px接缝，次级背景克制；许可证已随dist发布。见evidence/verification.md与native-about.png/native-minimum.png。
- T2: 原生AX只有一处链接、中文帮助及精确HTTPS地址，固定主窗口打开命令成功返回，仓库HTTP200；实际React组件中Tab焦点/Enter/左右区域各一次相同命令，装饰图标隐藏且无子焦点；深浅色/增强对比度/放大字体检查通过，无自动加星。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 有界About视图和固定公开仓库外链；复用平台打开、语言及主窗口校验，行为清楚且已实际核对。
- Snapshot: snapshot:tasks/artifacts/add-about-github-star-badge/evidence/c5841e8cfa29b5b2167cc55d2ccf6a49c769a70608f720f1f08570c87a68ccf9.json#c5841e8cfa29b5b2167cc55d2ccf6a49c769a70608f720f1f08570c87a68ccf9
- Evidence: Execution Log 001–004；verification.md、native-link-result.json、native-minimum-frame.json、browser-interaction.json及layout-matrix.json。
- Result clarity: 用户明确要求按给定SOP在About加入GitHub/Star；目的地由origin和HTTP200核实，一个链接两个视觉分段。
- Bounded impact: 仅新增About组件、十语言帮助、静态图标/许可和主窗口固定HTTPS打开命令；既有补全、权限、更新和其他脏工作区改动未重构。
- Low risk: 只读打开公开仓库；命令无URL参数、复用主窗口校验且异步5s超时，不新增认证、持久写入、令牌或加星API；失败局限于可恢复的链接错误。
- Sufficient verification: 原生界面/AX/打开成功/760px回读，与浏览器实际组件键盘/左右区域/色彩字体矩阵互证；类型、前端构建、Rust编译及许可比较通过。浏览器视口覆盖限制明确，未运行测试套件。
- Task fingerprint: ee81140530416bc923cec117ab531c0f5ad676de6a640f971c2679cdd9691968

## Verification

- Passed: 最终无诊断代码；当前源文件及证据已固定。pnpm run check、pnpm run build、cargo check -p beluga及git diff --check通过；原生窗口恢复940×690原位置，浏览器空间与Cua会话结束。SOP当前范围验收已完成，不认证其他输入安全任务。
