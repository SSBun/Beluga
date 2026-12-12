# 新增 Classic 与 Modern 补全方案设置

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-12 12:38) |
| Artifacts | [Artifacts](../artifacts/add-completion-scheme-settings/) |
| Kind | Task |

## Scope

在现有设置窗口新增 Scheme 分类，持久保存 Classic/Modern，并将选择同步到现有候选 WebView。Classic 默认保持现状；Modern 采用已确认的实心图标、自适应宽度和单行说明。不改解析、排序、插入或权限授权语义。不覆盖开始时 src/style.css 等无关未提交改动。

## Plan

1. 复用 settings.json 与 settingsChangedNotification，新增仅主设置窗口可写、限定两种值的方案设置入口。
2. 设置页提供 Classic/Modern 预览及保存反馈，使用现有多语言机制。
3. 候选渲染按方案选择；Modern 实心图标、单行说明和按整组候选内容计算宽度，Classic 分支保持旧组件行为。
4. 执行类型检查、前端构建与必要原生检查；浏览器验证实际组件、保存成功/失败和方案切换。按实际结果评估审查要求。

## Decisions

用户已确认完整实现目标。默认 Classic；无设置或无效设置回退 Classic。现有 autocomplete_request 限制只供候选窗口使用，不向设置窗口开放通用写入；新增窄范围读写命令，复用已有设置锁、原子写入和通知。主工程为 React/TypeScript + Rust/Tauri；无相应语言 code-style 引用，沿用相邻文件风格。项目长期记忆未初始化，本次不新建身份，使用当前源码与本会话设计作为依据。

## Execution Log

### 001 — 接入路径核查

现有设置侧栏为 src/App.tsx，候选组件位于 packages/autocomplete/src。Rust Store 从 settings.json 读取设置，候选通过 useBelugaSettings 订阅 settingsChangedNotification。现有列表默认行高 20 px、宽度 320 px，Classic 保持原规则。Modern 仅增加外观分支；复用现有原生 ResizeObserver 上报链路。已记录开始时存在的非本任务改动。

### 002 — 设置、列表与保存链路实现

新增仅主设置窗口可写的 set_completion_scheme 与读取入口，限定 classic/modern，保存复用现有 settings.json 锁及原子写入，写入后通知候选 WebView。设置侧栏新增 Scheme/样式方案页面，提供两卡预览、保存中/失败重试反馈，补齐 10 种语言。Modern 使用内嵌 Bootstrap Icons 1.11.3 实心 SVG 与 MIT 许可；按已有候选 type 及文件扩展名映射，宽度根据整组候选计算并限定 200–380 px（可用空间或自定义宽度更小时收缩），默认行高 28 px，底部说明单行省略。Classic 保留旧渲染分支、20 px 默认行高与 320 px 宽度。设置订阅调整为先订阅再读取，避免旧读取覆盖新通知。

### 003 — 构建与浏览器核对

根类型检查、候选包类型检查、前端完整构建、cargo check、最终 build:app 及内层/外层临时开发签名验证均通过；所改候选 TypeScript/CSS 的 Prettier 检查、git diff --check 和 10 语言键集合核对通过。未执行单元测试或项目测试套件。

真实前端组件在浏览器配合明确标注的模拟 IPC 验证：设置切换成功、模拟保存恢复、写入失败保留原选中并可重试。候选组件实测 Modern 命令行高 28 px、宽 269 px，切换选中项宽度不变；带别名和参数占位符的选项宽 364 px，底部和候选均 nowrap；Classic 恢复 20 px/320 px；无效设置回退 Classic。模拟 Tauri 的 settingsChangedNotification 经过真实路由和订阅链路，可将候选从 Classic 切为 Modern，再切回。截图及观测 JSON 位于本任务 evidence 目录；该部分不充作原生持久化证据。

### 004 — 原生保存与重启恢复核对

初次本地调试包启动显示空白，保存了 native-settings.png。检查构建输出发现本地包使用 dev 配置；恢复本地调试服务后原生设置页显示正常。使用 Cua 实际点击样式方案及 Modern，原生设置文件 autocomplete.scheme 值变为 modern；退出本次启动的应用后重启，Modern 控件 AXValue 仍为 1。随后实际切回 Classic，设置文件为 classic，保留原默认体验。最终原生界面截图见 native-modern-settings.png，重启与最终值见 native-persistence.json 和 native-restored-classic.json。这里验证的是连接本地调试服务的原生应用，不声称已验证离线发行包、真实终端写回或系统辅助功能授权。本轮未改变辅助功能权限。

### 005 — 最终外观自查

Modern 的长说明通过悬停查看完整文本，底部不提供多行展开。移除了该分支中不再适用的 Ctrl-K 展开提示，Classic 的说明快捷键保持原逻辑。仅影响 Modern 底部装饰，已重新执行类型、格式及差异检查，最终应用包重建和签名验证通过。浏览器最终观测见 final-candidate.json：28 px 行高、269 px 命令列表宽度、底部 nowrap、完整悬停文本及无失效快捷键提示。

### 006 — 对齐 Classic 字体和密度

用户反馈 Modern 字体观感过大，要求字体、图标尺寸、padding 和 margin 与 Classic 保持一致。浏览器修正前复现：Modern 行高 28 px、图标 16 px、左右 padding 各 10 px、gap 8 px，字体回退为 monospace；Classic 行高 20 px、图标 15 px、左 padding 4.8 px、右 0、图标 margin-right 5 px，名称使用 Monaco/Hack 回退。两者字号实际均为 12.8 px，观感差异来自字体与密度；Modern 底部还额外缩小至 10.24 px。

移除 Modern 独立行高与字体覆盖，复用 Classic 的 .text、pl-1.5、图标尺寸计算和 margin-right；底部复用 withSuggestions 的 padding、字号和斜体。实心图标、自适应宽度与单行省略保持。宽度测量同步使用相同字体与行内占用宽度。浏览器默认配置与 Menlo/18 px 自定义配置的两组比较，字体、字号、行高、图标尺寸、文字起点、gap、padding、图标 margin 及底部样式逐项完全一致；证据为 typography-before.json、typography-comparison.json 和 typography-modern.png。历史 002–005 中 28 px/16 px 的旧样式描述由本条取代。根与候选包类型检查、Prettier 及 git diff --check 通过，最终应用包构建与签名验证通过（typography-build.log），未执行项目测试。

## Task Summary

**设置页面**：[主界面](../../src/) 新增 Scheme 页面与两方案卡片，自动保存、失败反馈和十语言文案；未修改开始时已存在改动的 style.css。

**候选外观**：[候选组件](../../packages/autocomplete/src/) 新增 Modern 实心图标、扩展名映射、整组候选宽度测量与单行行尾/底部说明；Classic 复用原组件路径；Modern 的字体、字号、行高、图标尺寸和间距已改为同一套 Classic 规则。设置初始读取增加通知新鲜度保护。

**设置存储**：[原生应用](../../src-tauri/src/) 新增限定主窗口及 classic/modern 值的方案读写入口，复用既有存储与候选通知机制；未改权限、补全解析或插入入口。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 新增单一外观设置；复用现有设置锁、文件写入、通知与候选组件，Classic 通过原分支渲染，图标无新运行依赖。 | 未对原设置或窗口体系作重构；维持现有调试启动约定。 |
| Stability | A | 类型、构建、原生检查和签名通过；原生设置保存与重启恢复及浏览器通知已在前轮核对。本轮默认与自定义字体字号的 Classic/Modern 排版指标逐项一致。 | 未运行测试套件，未在真实终端实测按键拦截和写回，也未验证脱离调试服务的发行包。插入回调和引擎保持原逻辑。 |
| Completeness | S | Scheme、保存恢复与两种方案保持；新增字体、图标尺寸、密度与 Classic 完全一致的用户要求已由真实组件浏览器比较证实。 | 原生设置截图与候选浏览器观测是分层证据，不声称真实终端端到端运行已验证。 |

## Target
- [x] T1: 设置窗口新增 Scheme 页，可选择 Classic 或 Modern，选择保存并作用于实际补全列表。
- [x] T2: Classic 保留原列表设计；Modern 采用已对齐的实心类型图标、紧凑单行及内容自适应宽度，候选和底部说明均不换行。
- [x] T3: Modern 的字体、字号、行高、图标尺寸及内外间距与 Classic 一致，并遵循相同的自定义字体和字号设置。

## Result

- T1: Scheme设置与持久化链路保持，原生保存及重启恢复证据见native-persistence.json；本轮未更改设置入口和存储。
- T2: Classic旧渲染保持，Modern保留实心类型图标、自适应宽度及单行截断；默认行高改为与Classic相同的20 px，图标15 px。
- T3: typography-comparison.json中默认12.8 px与Menlo/18 px两组Classic/Modern的fontFamily、fontSize、rowHeight、iconSize、padding、gap、图标margin、文字起点和底部样式完全相等；截图已查看。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 本轮仅移除Modern独立排版覆盖并复用Classic现有尺寸规则。
- Snapshot: snapshot:tasks/artifacts/add-completion-scheme-settings/evidence/58db9ab3611a6e2d6152a2953a28afa4eb6a891212d1f10b4ceb4b8879a97ede.json#58db9ab3611a6e2d6152a2953a28afa4eb6a891212d1f10b4ceb4b8879a97ede
- Evidence: Execution Log 006、typography-before.json、typography-comparison.json、typography-modern.png及typography-build.log。
- Result clarity: 用户明确要求Modern字体、字号、图标尺寸、padding及margin与Classic一致。
- Bounded impact: 本轮只改五个候选前端文件，复用既有字体类、行高、图标尺寸与间距；持久化、解析和插入未改。
- Low risk: 可逆局部样式修正，无权限或数据变更，宽度测量随同排版更新。
- Sufficient verification: 真实候选组件默认及自定义字体配置下逐项测量相等；两级类型检查、格式、完整应用构建与签名通过；未运行测试套件。
- Task fingerprint: 834ee290b4448e83bccd39e289aa02e6efb97bb966a44ae9418f39e979a3d2f1

## Verification

- Passed: 当前33文件快照已固定；最新应用包构建及签名通过；默认与自定义排版指标逐项相等，实心图标和单行布局保持，自评与当前观测一致。
