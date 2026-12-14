# 排除未接受的 zsh 历史建议对补全的干扰

| Field | Value |
| --- | --- |
| Status | Completed (2026-12-14 15:54) |
| Artifacts | [Artifacts](../artifacts/fix-zsh-inline-suggestions/) |
| Kind | Task |

## Plan

用现有颜色协议传递 zsh 样式，核对未接受建议、接受建议和真实词中光标。保留此前重连修改。

## Execution Log

- 001: 修改提示符钩子与终端解析器，沿用已有 OSC 697 消息。无可用颜色时清空匹配，保留光标之前的真实字符。补充 core.rs 回归用例。没有 Rust 或 zsh 专用样式参考，按邻近代码编写。
- 002: 隔离 zsh 开发辅助进程对比 fg=8 和 fg=244，未接受时均为三字符、光标 3，接受后七字符、光标 7，左移两次后保留全行且光标 5。另查无颜色设置的实际输入。
- 003: 首次临时 Rex 在隔离 HOME 显示 Library，改为在隔离 Shell 明确切换项目 src 并读回工作目录。真实 zsh-autosuggestions 在 Rex 仍以索引色 8 展示 src/，代理只发送 cd 与空格。窗口 14501 显示 assets/、locales/ 和 ../。接受后完整输入到达，再左移时无候选窗。临时标签已关闭。见[面板截图](../artifacts/fix-zsh-inline-suggestions/evidence/cd-panel.png)及[运行记录](../artifacts/fix-zsh-inline-suggestions/evidence/cd-rex-log)。
- 004: 辅助程序 SHA-256 caf68c2a43e0fb99123d36bb9c792ac896edd419413ad67d9bec3294fc575630。cargo build --locked -p beluga --bin beluga-term、cargo check --locked -p beluga --bins --test core、zsh -n、git diff --check、beluga doctor 通过。回归用例仅编译，未运行测试套件。

## Task Summary

修正灰色历史建议的解析。已有终端需新开标签页加载新的辅助进程和钩子。仅验证指定颜色场景，不承诺识别无颜色或与语法高亮完全相同的样式。

## Self Assessment

- 简洁性 A。复用已有颜色协议，不引入依赖。
- 稳定性 A。真实输入前缀保留，空颜色不匹配，未改写入或按键拦截。
- 完整性 A。实际目录候选、灰色建议、接受后和词中光标均有观测证据。

## Target
- [x] T1: 输入 cd 加空格时按实际输入列出当前目录下的子目录；保留灰色历史建议、接受建议后的正常输入和真实词中光标保护。

## Result

- T1: 真实 Rex 目录回读为项目 src，灰色 src/ 保留，光标 3 处只上报 cd 加空格。截图显示 assets/、locales/、../。接受后输入完整，光标从 7 到 5 时保留全行，候选隐藏。
- Review gate: Skipped — See Review Assessment for the recorded exemption
## Review Assessment

- Schema: task-review-assessment/v1
- Level: R1
- State: Current
- Reason: 现有 zsh 样式协议和显示文本识别的局部修正。
- Snapshot: snapshot:tasks/artifacts/fix-zsh-inline-suggestions/evidence/c43f8270874fadb480bdf65da0d6d355c2b1307aa05f768181b32c4827a7cf4d.json#c43f8270874fadb480bdf65da0d6d355c2b1307aa05f768181b32c4827a7cf4d
- Evidence: 执行记录 001–004，cd-panel.png 和 cd-rex-log。
- Result clarity: 明确区分未接受的历史建议与已接受字符。
- Bounded impact: 只接入已有样式消息及解析保护，保留既有前端光标判断。
- Low risk: 不改键盘拦截或终端写入，特殊样式误识别风险限于候选内容，已核对普通及自定义颜色。
- Sufficient verification: 真实 Rex 端到端截图和 PTY 逐步输入观测、编译与语法检查。
- Task fingerprint: efae354b81add3c22123b3b73cdaaeb39c7c6f6daf7854c699b2417ad19aab3d

## Verification

- Passed: 工作目录、焦点、原生面板、真实字符与光标回读吻合，辅助程序可执行，临时标签页已关闭。未运行测试套件。
