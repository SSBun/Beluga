# 编写 Beluga 单文件架构与实现导览

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-12 11:40) |
| Kind | Task |

## Target
- [x] T1: 交付一份可直接打开并离线阅读的单文件 HTML，介绍 Beluga 的用途、组件边界和关键运行流程，并用当前源码解释自动补全从终端接入、光标定位、候选生成到写回的实现。

## Scope

交付项目技术导览。描述当前 macOS 本地 zsh 实现、发布与运行边界。产品代码和配置不在交付范围。

## Plan

1. 从终端启动、输入输出、桥接与候选消费点核对关键路径，补充权限、数据与更新入口。
2. 将导览、源码索引与可展开示例写入一个 HTML 文件。
3. 在浏览器验证桌面和窄屏阅读、章节导航及示例展开，并检查 HTML 对外部资源的依赖。

## Decisions

文档保存为 `docs/beluga-architecture.html`，使用中文和原生 HTML 交互。源码引用固定到本次核对的提交。

## Execution Log

### 001 — 核对导览范围和实现入口

以 `2250f84` 为源码快照。沿集成脚本、Rust 代理、Tauri Broker、WebView 状态与写回分支核对补全主路径，并查阅更新与发布的现有记录。

### 002 — 导览页面成形

交付文件已覆盖九个章节，提供源码快照、双 PTY 路径和可展开的 `git ch` 示例。页面样式与正文内嵌，源码链接只在主动打开时访问 GitHub。

### 003 — 浏览器和引用核验

在 Ego Chromium 直接打开本地 HTML。2016 像素宽度下点击首屏入口跳到补全流程，展开第二步后第一步折叠，消息示例可读。390 像素宽度下正文为单栏，页面宽度等于视口。检查两种视口截图，页面加载无额外资源请求。静态校验确认 60 个导航和源码链接有效，其中源码链接依据本地 Git 对象核对路径、行号和标题。

## Task Summary

**技术导览** [beluga-architecture.html](../../docs/beluga-architecture.html) 汇集 Beluga 的架构、关键实现、数据与权限、发布更新，以及性能与运行边界。以可展开示例贯穿终端输入、候选与写回链路。

## Self Assessment

| 维度 | 等级 | 依据与证据 | 限制 |
| --- | --- | --- | --- |
| 简洁性 | S | 单份 HTML 内嵌 CSS，并用原生目录链接和展开控件，无 JS 或构建依赖。 | 源码在线跳转依赖 GitHub，页面正文可以离线阅读。 |
| 稳定性 | A | 本地文件在 Chromium 桌面与窄屏均可渲染，导航跳转与原生展开观察通过，源码目标由 Git 对象核对。 | 未在其他浏览器逐项重验，源码说明固定为当前核对版本。 |
| 完整性 | S | 九个章节覆盖组件边界与端到端补全，并收录本地数据、辅助功能、发布和性能。每条主路径均有源码入口。 | 单文件示例用于讲解，现有应用的真实交互验收范围在正文注明。 |

## Result

- T1: docs/beluga-architecture.html 在 Chromium 通过 file URL 打开，九章节完整渲染，无外部资源请求。补全示例展开与目录跳转成功。390 像素窄屏无页面横向溢出。静态核对 60 个链接，关键实现引用固定到 2250f84。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 单文件技术文档，使用原生 HTML 展开和锚点，实际影响仅为离线阅读。
- Snapshot: docs/beluga-architecture.html sha256:981f8413cd56e444a5bba324352f600afa5a0d79282e3c09a1679dad02aeed49
- Evidence: 任务执行记录 003、静态链接检查和两种视口的 Chromium 读回。
- Result clarity: 主要架构与完整补全链路在同一文件呈现，内容用固定提交支撑。
- Bounded impact: 单个新增文档脱离应用运行入口，页面不加载远程资源。
- Low risk: 无脚本、安装、权限变动或外部写入，内容和布局问题可在文档内修正。
- Sufficient verification: 核对当前文件摘要、源码引用、目录与展开、桌面和 390 像素视口。
- Task fingerprint: ce2f0d3806e4235b5edff1003f86fbce1ba4a22875b1a3f870a5a2e12471ea66

## Verification

- Passed: HTML 摘要与浏览器及静态检查时一致。git diff --check 通过，当前记录检查有效，未运行项目测试套件。
