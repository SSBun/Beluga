# 完善 Beluga 产品体验、多语言与 GitHub 项目交付

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-08 16:05) |
| Kind | Queue |

## Scope

按用户确认完成应用修复、十语言界面及公开 GitHub 交付。十语言为 en、zh-CN、zh-TW、ja、ko、de、fr、es、pt-BR、ru。公开目标为 SSBun/Beluga，保留合法版权/许可证；排除本机任务和诊断资料。用户已明确批准创建公开仓库及推送，不重复请求该授权。系统授权由用户授予；不运行测试套件，不创建 worktree。

## Plan

1. fix-beluga-identity-integration-ui：修复名称、安装状态及截图指定冗余。完成并核验后进入下一项。
2. localize-beluga-ten-languages：基于精简后的界面完成十语言、语言持久化和权限引导。
3. publish-beluga-github-readmes：基于最终应用交付十语言 README、截图、封面及公开仓库，再做整体核验。

## Decisions

用户已确认完整目标、十语言范围、公开仓库 SSBun/Beluga。GitHub CLI 当前登录 SSBun 且具有 repo/workflow scope；目标仓库当前不存在，无远程配置。移除原来源 UI 不删除许可证文件或必要版权说明。分享封面优先沿用现有鲸尾品牌的可编辑素材。

## Execution Log

### 001 — 对齐与依赖

已查看两张原始截图，确认移除通用页整个终端区域及关于页来源行。工作区已有前轮改动，后续以各子任务前基线区分增量。按修复、界面语言、公开交付顺序执行。

### 002 — 首项实现及审查能力阻塞

第一子任务的 Dock 名称、首次终端状态与精简界面已完成实现和实际自检，证据见该子任务 Execution Log 002。当前会话缺少原生 subagent/subagents_enable 工具，无法执行 Required 的 R2 独立只读审查，第一子任务已保存 Blocked。依序停止后续执行；十语言和公开仓库交付尚未开始，未创建远程仓库、未提交或推送项目。用户对完整目标和公开范围的接受保持，不需重复确认。

## Block

Reason: 首个子任务 fix-beluga-identity-integration-ui 缺少 Required 独立审查所需的原生子代理工具，尚未满足完成门槛。

Unblock when: 恢复原生 subagent 工具与真实只读 fresh Reviewer 启动能力，重新核对并完成首子任务审查；然后按 next 顺序执行 localize-beluga-ten-languages 和 publish-beluga-github-readmes。

## Target

- [ ] T1: Dock 显示 Beluga，既有终端集成状态无需重新安装即可准确展示，通用页和关于页按用户截图精简。
- [ ] T2: 应用提供可切换并持久保存的多语言界面，保留已有配置和终端功能。
- [ ] T3: 项目具备标准完整多语言 README、真实状态徽章与浏览量徽章、分享封面，并在用户 SSBun 账号建立对应 GitHub 仓库及可用的项目文档入口。

## Children

1. [修复 Beluga Dock 名称、集成识别与设置冗余](fix-beluga-identity-integration-ui.md)
2. [为 Beluga 应用提供十种语言与持久化切换](localize-beluga-ten-languages.md)
3. [交付 Beluga 多语言 README、分享封面与 GitHub 仓库](publish-beluga-github-readmes.md)
