# 项目目录更名与标准 README 补全

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-08 14:14) |
| Artifacts | [Artifacts](../artifacts/rename-folder-standard-readmes/) |
| Kind | Task |

## Scope

将根目录从 Fig-Verge 改为 Beluga，完善中文项目入口、文档导航与品牌说明，复用既有鲸尾图标和真实界面截图，准备分享封面。保留已有未提交改动、内部标识、数据目录与历史证据；不改远程设置、不发布、不运行测试。多语言规范与项目中文文档规则冲突，按中文规则交付并公开列出缺项。

## Target
- [x] T1: 项目根目录名称与正式项目名称一致，README 按适用规范补全且内容和链接与实际项目一致

## Plan

1. 已完成源码、构建入口、品牌素材、截图及有效路径引用核对。
2. 已完成中文 README、文档导航、品牌说明与分享封面。
3. 已移动目录并通过新路径类型检查、前端构建及本地链接核验。
4. 移除旧路径临时符号链接，复查交付文件指纹与非本次变更文件，保存最终快照并完成 R1 核验。

## Decisions

用户在完整 Task Target 后回复 yes，同意目录更名为 Beluga、补全 README，并保留内部兼容标识和数据路径。未授权远程配置或发布。历史任务与构建日志中的旧路径是当时证据，不机械替换。仓库没有配置远程地址，反馈入口使用本地交付说明而不编造链接。

## Execution Log

### 001 — 对齐及初始核对

产品名和窗口标题已为 Beluga，根目录仍为 Fig-Verge。README 及多个源码文件存在前次任务未提交改动；本次仅编辑相关文档和新增展示素材。目标 Beluga 目录不存在。任务 CLI 实际沿用 tasks/ 存储，不迁移。现有通用页截图已查看，品牌与当前界面源码一致；它是既有运行截图，不代表本次重新验证候选交互。

### 002 — 文档与展示素材

根 README 完善项目定位、安装与首次使用、权限、签名、Shell 文件影响、配置、架构、限制、反馈和许可；补上开发模式需单独构建终端组件的前置条件。新增 docs/README.md，更新品牌 README 与两份专题文档中的当前产品名。复用已有鲸尾图标与实际通用页截图。ImageMagick 输出存在字体和渐变问题，已以 Chromium Canvas 正确导出 1280 × 640 PNG，并查看成图；可编辑 SVG 内嵌原图。实际查看了 README 本地深浅色预览，图片正常、三张表格已解析、没有水平溢出。未验证 GitHub 实际渲染。

### 003 — 目录移动及新路径检查

根目录已移动到 /Users/caishilin/Desktop/Beluga。在新路径执行 pnpm check 和 pnpm build 均通过，构建含 8 个成功工作区任务；未运行测试、原生应用构建或授权后交互。55 个本地链接及锚点检查通过，截图与历史原图字节一致；457 个非本次变更的受跟踪文件与移动前 SHA-256 一致。没有改写历史任务中的旧路径。暂以旧路径符号链接维持本会话工具运行，交付前移除并检查旧路径不存在。新增的并行任务记录不是本任务改动，予以保留。

## Task Summary

**项目入口**：[README](../../README.md) 补全中文产品介绍、上手、配置、限制、开发与许可，保留旧标识兼容说明，并公开标记多语言与远程配置缺项。

**文档**：[docs](../../docs/) 新增 README 导航和稳定的真实设置页截图，两份专题文档的当前产品名改为 Beluga，保留历史验收边界。

**品牌素材**：[assets/branding](../../assets/branding/) 更新正式名称与维护说明，新增内嵌图标的 SVG 分享封面及对应 PNG。

**项目目录**：根目录由 Fig-Verge 移至 Beluga；不更改内部应用标识、数据路径、包名及用户 Shell 配置。

## Self Assessment

| Dimension | Grade | Basis and evidence | Limitations |
| --- | --- | --- | --- |
| Simplicity | S | 复用现有品牌、截图和开发入口，仅更名目录及编辑相关文档、展示资源，无新依赖或源码调整。 | 未重写上游包 README，避免扩大与根项目入口无关的变更。 |
| Stability | A | 新目录类型检查与前端构建通过，55 个本地链接和锚点有效；457 个非本次变更受跟踪文件字节保持一致。证据见[核验摘要](../artifacts/rename-folder-standard-readmes/evidence/verification.json)、[类型检查](../artifacts/rename-folder-standard-readmes/evidence/typecheck.log)与[构建日志](../artifacts/rename-folder-standard-readmes/evidence/build.log)。 | 未运行测试或原生重构建；外部 IDE、快捷方式及已安装终端支持的旧绝对路径需按 README 说明从新位置重新打开或安装。 |
| Completeness | A | 根 README、文档首页、品牌说明、真实截图与 1280 × 640 可编辑分享封面已交付，既定目录更名已执行；缺项与限制均公开。 | 中文规则下未交付其余九种语言；远程仓库未配置，Social preview 和 GitHub 在线渲染尚未核验，未宣称全套远程标准完成。 |

## Result

- T1: 根目录现为 /Users/caishilin/Desktop/Beluga，旧目录及临时链接已不存在。中文根 README、文档首页、品牌说明、真实截图和 1280×640 分享封面已交付；55 个本地链接及锚点有效，新路径 pnpm check 与 pnpm build 通过，457 个非本次修改受跟踪文件字节一致。按中文规则公开保留其他九语言缺项，GitHub Social preview 未配置；未运行测试或原生构建。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 仅移动项目根目录与编写相关中文文档和展示素材，不改程序行为；复用现有品牌与截图并明确列出标准例外及验证限制。
- Snapshot: snapshot:tasks/artifacts/rename-folder-standard-readmes/evidence/c293c2f80f9c57334f3d9fb0b75989aa7d931ecd2cc3836538b0fde7d8a5b1b5.json#c293c2f80f9c57334f3d9fb0b75989aa7d931ecd2cc3836538b0fde7d8a5b1b5
- Evidence: tasks/artifacts/rename-folder-standard-readmes/evidence/verification.json、link-check.json、typecheck.log、build.log、readme-dark.png、readme-light.png；8 文件托管快照。
- Result clarity: 用户确认目录更名为 Beluga、补全文档、保留内部标识与数据兼容；中文规则和远程配置边界均公开说明。
- Bounded impact: 有效配置、构建入口及终端组件查找已核对，无源码根目录硬编码需改；历史日志路径保留，外部旧路径恢复方法已写入 README。
- Low risk: 同一父目录内可逆移动，目标原不存在；不改用户设置、Shell 配置或数据，不修改远程和许可证；原有源码与其他受跟踪文件均按 SHA-256 保持。
- Sufficient verification: 新目录类型检查和前端构建通过，55 个本地链接与锚点有效；本地深浅色预览与分享封面已目视核对，最终内容指纹与旧路径移除均检查。
- Task fingerprint: a0c42dfedf0326458c31b67c5088d8991b8c52b0bb5ae5de9562a9f6cac5bd0f

## Verification

- Passed: 旧目录入口及临时链接不存在，新目录为 Beluga；最终 8 个交付文件和 457 个非本次修改文件指纹一致，托管证据校验与 Markdown 空白检查通过；55 个链接复查通过。未运行测试、原生重构建或 GitHub 在线核验。
