# 交付 Beluga 多语言 README、分享封面与 GitHub 仓库

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-10 17:46) |
| Artifacts | [Artifacts](../artifacts/publish-beluga-github-readmes/) |
| Kind | Task |
| Parent | prepare-beluga-multilingual-github |

## Target
- [x] T1: 完整十语言 README、导航、徽章、真实截图、分享封面及必要来源许可说明均可用且事实一致。
- [x] T2: SSBun/Beluga 的完整 README 与正式素材已推送，本轮提交排除本机任务记录、诊断日志、私人路径和凭据；保留现有仓库、权限、许可证和已发布版本。
- [x] T3: 核验 GitHub 文档和资源链接及 Social preview 元数据，明确无法完成的外部步骤。

## Scope

用户在上一轮审查列出缺项后明确要求“complete the sop requirements”，直接授权补齐 github-readme-best-practices 的完整交付：十语言、下载优先首屏、事实更新、真实产品展示、既有品牌封面、远程 Social preview 配置与实际渲染验证。此次明确的多语言要求作为通用中文文档规则在这些翻译文件上的例外；沟通和任务记录仍为中文。

本节点现在由用户直接要求执行，不自动恢复父 Queue 或改写其他节点的独立复核状态。仓库早已存在且 v0.2.5 已公开；复用现有仓库，不新建、不改权限、不移动标签、不更换品牌、不发布新应用版本。当前文档提交排除任务和诊断资料；不重写已经公开的 Git 历史。

## Plan

1. 从 v0.2.5 发布与源码核对平台、安装、终端、权限、更新、命令及许可事实，移除发布源未配置、目录更名等过时文字。
2. 沿用鲸尾图标，维护 1280×640 可编辑 SVG 与 PNG，移除过时 0.1.0 宣传，加入 Rex；核对缩略可读性。
3. 根 README 使用英语；其余九语言位于 docs/i18n/<locale>/README.md。十版语义完整对应，统一语言顺序、命令、链接与事实。
4. 核实并取得当前界面真实截图；不重启现有实例、不改变用户权限或 Shell 支持，不把概念图或旧界面当成新版本实测。
5. 核对本地链接、资源、语言完整性及 GitHub Markdown；将封面上传仓库 Social preview，读取 og:image／twitter:image 并下载图片核对。
6. 仅提交和推送 README、翻译、品牌素材与正式文档资源，核对 GitHub 深浅色渲染。使用非测试验证，不运行项目测试套件。

## Decisions

SOP 已完整读取。沿用现有品牌与封面源，采用矢量排版更新，不调用 AI 生图。当前 GitHub 账号 SSBun，目标公开仓库 SSBun/Beluga，发布版 0.2.5。既有 settings-general.png 和封面均含 0.1.0，截图还显示已移除的终端卡片，需要更新。

## Execution Log

### 001 — 恢复本节点与核对事实

用户明确要求补齐上轮列出的 SOP 缺项。旧父项仍因其他节点独立复核阻塞，本轮只执行用户直接指定的 README 交付。工作区起初干净，GitHub 登录与已公开 0.2.5 确认。检查时没有现有 Beluga 应用进程或窗口，只有其他 Pi 进程的 BELUGA_TERMINAL 环境标识。

### 002 — 当前截图与封面更新

从已验证的 0.2.5 ZIP 解包并后台启动临时实例，窗口实际显示 0.2.5 和十语言选择，采集真实通用页；没有修改系统权限或安装终端支持，截图后退出本任务拥有的临时进程。更新 SVG／PNG 为不固定版本的封面，补上 Rex 与 ad-hoc／未公证说明，沿用原鲸尾。

### 003 — 十语言与公开提交

生成英语根 README 与 docs/i18n 下九种完整翻译。每版六个章节、三个相同命令块，统一版本、环境、安装影响、更新、配置路径、限制、证据与许可；全部本地链接和锚点检查通过。更新文档索引与旧许可锚点。用户本轮目标是现有仓库的 SOP 补齐，因此 T2 改为本轮实际推送和提交排除边界，不再要求重复创建已经存在的仓库。

公开提交 2250f84 仅含16个授权文档及素材文件，已推送 main；排除本任务记录和诊断，未移动任何发行标签或修改应用版本。CI和发布徽章实际分别返回 passing 与 v0.2.5。

### 004 — GitHub 交付核对

Social preview 已通过 SSBun 登录页面上传。匿名公开 HTML 的 og:image、twitter:image 指向同一托管URL，实际下载查看后尺寸1280×640和SHA-256均与本地PNG相同，320×160缩略名称可读。实际打开十个GitHub页面，逐页确认六章节、三个代码块、十语言互跳和六图片成功加载；原生light／dark CSS页面级预览可读，没有改账户主题。浏览器与Cua会话均已结束。

## Task Summary

已交付完整十语言 README、动态CI／Release徽章、下载优先导航、0.2.5真实截图、更新的分享封面源文件和PNG，并完成GitHub Social preview配置及元数据／图片核对。文档源码提交2250f84；任务与证据保留本机。父Queue和其他任务的R2独立复核状态未改变。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | A | 复用既有品牌、截图入口和GitHub原生Markdown；只更新正式文档与素材，无新增运行时依赖或应用功能。 | 十语言正文按SOP同步维护，今后事实变更仍需同步十版。 |
| 稳定性 | A | 本地链接／锚点／代码块检查，十个实际GitHub页面与60张图片，明暗样式、徽章、分享元数据与返回图片均已核对。 | 翻译未做母语者逐句审校；未测试第三方分享缓存刷新。 |
| 完整性 | S | 本轮SOP十项完成标准有逐项证据，已推送全部公开内容并配置真实Social preview，现有品牌、许可、发行与隐私排除边界保留。 | 无已知SOP交付缺项；原生完整候选交互、升级、权限连续性属于明确披露的产品验证边界。 |

## Result

- T1: 十语言完整README已在2250f84公开，每版六章节和三个相同代码块，十语言互跳、Logo、真实0.2.5截图、徽章、许可及更新封面齐备；本地路径和锚点检查通过。见evidence/verification.md、local-validation.json。
- T2: 2250f84已推送SSBun/Beluga main，仅16个正式文档和素材文件，不含本轮任务／诊断／凭据；没有修改应用、版本、许可、权限或既有发布。见evidence/summary.json。
- T3: 实际打开十个GitHub页面，六章节／三个代码块／十链接导航和每页六图片均正确，60图全部加载；原生明暗样式可读。Social preview已上传，匿名og:image与twitter:image一致，返回1280×640图片SHA-256匹配本地，已查看全图和缩略。见evidence/github-render-*.json、social-meta.json、readme-light.jpg、readme-dark.jpg。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 仅文档翻译、链接、既有品牌排版与单一仓库的分享图片，无应用代码或安全／权限变更；结果明确、影响边界可复核，符合R1。
- Snapshot: snapshot:tasks/artifacts/publish-beluga-github-readmes/evidence/1e7d6be0a2575e1e90273e65ec0b9e36a000698bb70a67229ac15e0bdb6b64bd.json#1e7d6be0a2575e1e90273e65ec0b9e36a000698bb70a67229ac15e0bdb6b64bd
- Evidence: evidence/verification.md与summary.json；十版语义逐项同步、所有本地路径／锚点／代码块检查、十个真实GitHub页面及分享元数据／图片核对。
- Result clarity: 用户明确要求补齐README SOP，十语言、首屏、截图、品牌封面及远程预览标准均有逐项结果。
- Bounded impact: 变更限定16个正式文档／素材和仓库Social preview图，未改应用、版本、权限或许可；关联文档锚点同步修复。
- Low risk: 文档与图片可由正常Git提交或重新上传恢复，不涉及代码执行能力、账号访问、私钥或发布归档。
- Sufficient verification: 十页GitHub实际渲染、60图、相同命令块与事实、导航／资源／锚点、动态徽章及匿名分享图片SHA均有直接证据。
- Task fingerprint: e6a96054ca865330bc04bf62b834fb5dd7b8e40de4041fe27198374712a90245

## Verification

- Passed: 公开main为2250f84；十语言实际页面完整，GitHub原生明暗预览及封面缩略已查看，Social preview已配置并核对返回图片；证据保留本机。未运行单元测试或项目测试套件，原生完整交互和升级边界如实保留。
