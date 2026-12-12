# 将README功能介绍改为用户价值文案

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-13 00:49) |
| Artifacts | [Artifacts](../artifacts/rewrite-readme-feature-benefits/) |
| Kind | Task |

## Scope

用户针对已发布README截图要求功能区使用简单词语介绍应用作用、鼓励试用。本轮仅改英语及九种译文的功能段，把本机存储/联网/可信规格说明放入支持范围；不重写品牌、安装、版本或发布资产。沿用本会话既有当前仓库提交与推送授权，将文档修订单独提交并推送，不创建新发行版或移动0.3.0标签。

## Plan

1. 核对实际功能入口，围绕命令提示、说明、路径选择、常用终端与外观偏好写五点用户收益。
2. 同步十语言，保留必要限制、原安装步骤和代码块。
3. 用GitHub Markdown渲染器和本地链接检查核对，提交并推送仅文档改动，验证远端字节。

## Execution Log

### 001 — 文案重写与事实核查

截图对应README的What Beluga does。已读取完整README SOP；默认英语入口和九译本保持一致。功能段改为五条使用收益和简单试用入口，原数据/HTTPS/可信来源说明移至支持范围。命令说明已追到Description组件，样式设置和四终端入口为已发布0.3.0功能。历史建议存在可选模式及模板条件，避免把它写成默认可用的完整历史命令搜索卖点，改写为更直接的文件/文件夹路径选择。移除功能区中窗口隐藏/退出服务的生命周期细节，相关使用限制仍在原专题文档。

### 002 — 十语言检查通过

十文件均通过GitHub Markdown API实际渲染：每份恰好五条功能、五个粗体标签及一个试用链接；粗体标点位置和空白正确。相对链接均存在，六章节结构不变，安装/更新/构建/许可正文与三个代码块未改；支持范围只增加搬移的说明。核对结果与渲染HTML保存至evidence/markdown-checks.json。未运行测试套件，不改应用行为或发行包。

### 003 — 文档推送与远端回读

文档提交50255bea1bdcc44ec0b66f0b646ec29122e63647已推送origin/main，仅含十个README。通过GitHub内容API逐一回读main的十文件，字节均与本地一致；远端main引用与该提交匹配。v0.3.0仍指向5e7ac47，没有新标签或发行包变更。结果保存在evidence/remote-verification.json。

## Task Summary

**README功能文案** [项目根目录](../../)：英语及九译本同步为命令提示、选项说明、路径选择、原终端及偏好设置五点收益，加简单试用入口；必要联网与可信来源说明移到支持范围，安装等其他正文保持原样。

**文档验证** [tasks](../)：保存GitHub Markdown渲染、相对链接及远端字节核对结果，单独提交并推送文案修订，未修改应用或发行版本。

## Self Assessment

| 维度 | 等级 | 依据和证据 | 局限 |
| --- | --- | --- | --- |
| 简洁性 | S | 五点简短收益与一个入口，沿用既有标题、语言目录和品牌；没有重写整份README。 | 支持范围保留必要术语，功能区不展开其实现。 |
| 稳定性 | A | 十语言GFM实际渲染与链接检查通过，其他四个章节和三个代码块逐字保持，十远端文件回读一致。 | 未重新启动应用或做交互验证，也未做母语者逐句审校。 |
| 完整性 | S | 功能区用简单具体的用户行为介绍已发布功能，语义同步十语言，必要限制保留，GitHub默认文档已更新。 | 属局部文案修订，不声称重新验收整份README的旧截图或应用行为；测试套件未运行。 |

## Target
- [x] T1: 英语及九种译文的功能区用简单具体的话介绍已具备的功能和使用价值，鼓励尝试，不堆叠实现细节或夸大支持范围。
- [x] T2: 联网与可信来源等必要限制保留在适当章节，十语言语义一致且Markdown与链接检查通过。

## Result

- T1: 英语及九译本已同步为五点具体用户收益（命令提示、说明、路径选择、熟悉终端与偏好）和简单试用入口，去掉上游解析器/生命周期实现细节，不宣传默认完整历史搜索或无限平台兼容。
- T2: 原本机/HTTPS/可信规格说明已放到支持范围；十语言五条列表与粗体经GitHub GFM渲染，所有相对链接存在，安装/更新/构建/许可和代码块不变。50255be推送后逐一回读十文件字节一致，0.3.0标签未动。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 局部README文案与说明重排，语义有既有已发布能力依据，无应用逻辑、安装或发行变更。
- Snapshot: git:50255bea1bdcc44ec0b66f0b646ec29122e63647;manifest:tasks/artifacts/rewrite-readme-feature-benefits/evidence/remote-verification.json#sha256:d0e7c64a55608c59557554a69965e6f98dca5fd8ccef766deecf256882917c71
- Evidence: Execution Log 001–003；markdown-checks.json与remote-verification.json。
- Result clarity: 用户明确要求功能区用简单词语介绍应用用途并鼓励试用；五条用户行为及入口直接满足。
- Bounded impact: 只修改十语言README的功能段并搬移必要说明，其他章节/代码块与品牌资源不变；文档单独提交，发行资产不变。
- Low risk: 可恢复的纯文案；没有新增权限、性能承诺或完全离线声明，必要限制仍可查到。
- Sufficient verification: 十语言GitHub Markdown渲染、五列表/粗体/链接、原章节/代码块一致性和远端内容回读均通过。
- Task fingerprint: 85150276b4b9842d6b62fc40a2ab9b987b682cb1c3a8f718b41e2741e581068a

## Verification

- Passed: GitHub main上的十份README已与检查版本一致，更新提交50255be；v0.3.0源码标签不变，git diff --check通过。未运行测试套件；最后仅同步本次任务完成记录。
