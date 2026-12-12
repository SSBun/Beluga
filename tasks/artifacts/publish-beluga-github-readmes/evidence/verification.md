# README SOP 完成检查

检查对象：SSBun/Beluga，公开文档提交 `2250f84`，2026-12-10。用户明确要求完整执行 github-readme-best-practices，十语言文件作为本轮明确授权的文档语言例外。

| SOP 条件 | 实际结果 |
| --- | --- |
| 项目事实、版本、安装与限制准确 | 十版统一 0.2.5／build 7，保留 ad-hoc／未公证、首次允许、辅助功能权限、新开 zsh 会话和未验证边界。去除未配置发布源、目录更名等过期描述。 |
| 专属 Logo | 复用用户鲸尾原图派生的现有 App 图标，十页均加载成功，无品牌重绘或 AI 生图。 |
| 首屏层次与主要动作 | Logo、名称、定位、说明、实际 CI／Release／平台／许可徽章、下载入口、语言导航、截图依次呈现。 |
| 真实产品展示 | 从已核验的发行 ZIP 启动 0.2.5，窗口实际显示版本 0.2.5 与语言选择；截图不含个人数据或已移除终端卡片。结束后退出本任务启动的临时实例，未修改系统权限或安装终端支持。 |
| 十语言完整同步 | English 根 README；zh-CN、zh-TW、ja、ko、de、fr、es、pt-BR、ru 在 docs/i18n。每版六个完整章节、三个相同命令块及相同事实，没有摘要版。 |
| 导航、路径、代码示例 | 本地检查全部资源和 Markdown 锚点；实际打开 GitHub 十页，互跳目标完整、每页六图片全部成功加载，共 60 张。 |
| 分享封面 | 1280×640 PNG 与可编辑 SVG；沿用鲸尾，移除 0.1.0 固定版本，补充 Rex 和免费分发限制。已查看原图与320×160缩略图，名称与标识清晰。 |
| Social preview 配置与元数据 | 以 SSBun 在仓库 General → Social preview 上传；匿名公开 HTML 的 og:image 和 twitter:image 指向同一 GitHub 托管封面。已下载并查看返回图，尺寸与 SHA-256 均匹配。 |
| 实际 Markdown 与明暗可读性 | 已打开全部十页，检查章节、表格、代码块、链接和图片。另用 GitHub 原生 light／dark CSS 做页面级预览并查看截图，没有更改账号主题偏好。 |
| 如实表达验证边界 | 十版均说明专题指南仍为简体中文；实际候选交互、A→B、权限连续性和最低系统版本未独立验证；不把截图等同完整功能验收。 |

## 关键证据

- [本地检查](local-validation.json)：十语言路径、文档锚点、代码块一致性和关键事实。
- [GitHub 页面第一组](github-render-1.json)、[第二组](github-render-2.json)、[第三组](github-render-3.json)：十个实际页面的语言导航、正文和六张已加载图片。
- [明色截图](readme-light.jpg)、[暗色截图](readme-dark.jpg)：GitHub 原生样式的页面级预览。
- [分享元数据](social-meta.json)：匿名页面 og:image／twitter:image。
- [汇总](summary.json)：发布提交、16个公开文件、60张图片和验证边界。

分享图片 URL：https://repository-images.githubusercontent.com/1490833640/2dff40ee-78a6-4bde-9bf8-5b005ca6c59a 。SHA-256：`ccd7b1ed1500e7c9e0ae6df1be3b7a374f99fcc8ff8e870ca1fc7029c2dc4fd7`。

CI 徽章实际返回 `CI - passing`；Release 徽章实际返回 `release: v0.2.5`。没有虚构通过状态、用户数量或性能指标。

## 提交边界

`2250f84` 只提交根 README、九种翻译、文档索引及修正的许可锚点、品牌说明、SVG／PNG封面、实际设置页截图，共16个文件。未提交本次任务记录、诊断、验证截图或凭据；既有历史未改写，未更改仓库权限、许可证、应用代码、版本或发行标签。

本轮不运行单元测试或项目测试套件。没有逐条重跑安装支持、doctor --fix 或源码构建等会影响环境或重复原生构建的命令；相关命令与现有源码／发布证据核对。没有母语审校或第三方平台分享缓存刷新验证，不将这些宣称为已完成。
