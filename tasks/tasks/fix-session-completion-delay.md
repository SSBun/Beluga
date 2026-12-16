# 修复并测试 Rex 新建和切换会话后的补全显示

| Field | Value |
| --- | --- |
| Status | Blocked (2026-12-14 17:32) |
| Artifacts | [Artifacts](../artifacts/fix-session-completion-delay/) |
| Kind | Task |

## Scope

修复已连接的本机 Rex 会话首次输入和切换恢复，保留焦点、写入及粘贴保护。用户明确要求测试。保留当前工作区其余改动。

## Plan

1. 在独立线程核对 Rex 初始焦点，优先使用实时报告。区分切换恢复和正常编辑。
2. 运行回归用例与临时 Rex 双标签页验证。记录未通过用例和适用范围。
3. 宿主未提供全新只读子 Agent 派发能力，独立审查待恢复。

## Execution Log

- 001: 先前的隔离观察 result 中新标签缺少初始焦点，切回后整行变化导致候选隐藏。新版辅助程序仅在本地 Rex 环境读取当前窗格所属会话的活动窗口和焦点标识，禁用服务自启动，查询不阻塞 PTY。实时焦点报告优先。应用回放区分切换状态，前端按输入消息分类，保留普通粘贴隐藏。
- 002: 回归运行发现上次灰字处理对已接受字符的边界偏一，按迭代器返回下一位置的语义修复。断线用例改为等到新提示符再申请拦截，并按新版重连行为验证保留用户钩子和目录。未运行额外的外部安装或更新。
- 003: 运行 cargo test --locked -p beluga --no-fail-fast 共 55 项通过。相关前端 12 项通过。全量 Vitest 299 项通过，11 项失败。用 1ec3003 的归档源码复现同样的两个设置测试文件中全部 11 项失败，均缺少 LanguageProvider。未调整无关的界面用例。根项目和补全包类型检查、构建、格式及差异检查通过。
- 004: 早期并行验证有一次收到焦点但未观察到面板，原因未确定。随后两轮单独启动的临时真实 Rex 双标签页均确认前台 AXTextArea，首次 ls 加空格、cd 加空格以及切回后候选可见，同一会话新建与切回的截图摘要一致。后台追加减号后前台截图不变，Tab 仅把前台命令补成 cd Library/，另一标签保持 ls -。粘贴 git che 后面板隐藏。最终一轮切回已在后台变更的内容时约 0.31 秒后观察到面板，不承诺固定延迟。临时标签和实例均已清理。见[运行记录](../artifacts/fix-session-completion-delay/evidence/accept)。

## Task Summary

开发版已实现并验证新建和切回会话时无需额外按键。旧辅助进程不会热加载初始化逻辑。Rex CLI 不可用或无法验证窗格时仍依赖实时焦点事件。独立审查未执行。

## Self Assessment

- 简洁性 A。限定 Rex 入口一次性查询，复用现有恢复协议和前台检查。
- 稳定性 B。覆盖实时焦点优先、后台输入与实际写回，多线程及快速切换仍需独立审查。
- 完整性 A。核心场景双轮实测，保留一次无面板观测和既有设置页测试失败说明。

## Block

- Reason: 当前宿主没有能够派发独立上下文且强制只读的子 Agent 工具，不能完成输入与焦点路径的必需审查。
- Unblock when: 宿主提供独立只读 Reviewer 派发和报告持久化能力后核对快照，完成独立审查与发现闭环。

## Target
- [x] T1: 新建 Rex 会话首次有效输入即显示候选，切回已有输入的会话无需额外按键即可恢复；测试多会话焦点隔离和粘贴保护。

## Result

- T1: 1ec3003 加当前工作区。执行记录 003–004 和 accept、runtime5 证据，两个 Rex 标签首次输入与切换均恢复候选，后台未误写，粘贴隐藏。55 项 Rust 和 12 项相关前端通过。11 项设置页基线失败。
- Review gate: Required — 独立复核跨会话焦点隔离与真实输入行为。
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R2
- State: Stale
- Reason: Rex 焦点、按键和写入端涉及跨线程的条件，需独立核对。
- Snapshot: snapshot:tasks/artifacts/fix-session-completion-delay/evidence/eac66c3b84d9dd958b07a9bb86b61d3ef18d975c6e6871b388988e465a3be612.json#eac66c3b84d9dd958b07a9bb86b61d3ef18d975c6e6871b388988e465a3be612
- Evidence: 执行记录 001–004 和真实窗口截图、accept、rust4、unit4。
- Task fingerprint: c4cab58dd6f7da2f653737d05a96c20e2412f6dd978262b52c1d0d310df6f0b5
