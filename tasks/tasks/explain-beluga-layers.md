# 核查 Beluga 分层与协议

| Field | Value |
| --- | --- |
| Status | In Progress (2026-12-14 14:33) |
| Kind | Task |

## Target
- [x] T1: 以实际调用链说明项目分层、协议与边界

## Result

- T1: 804d0d2 工作区静态核查。app.rs 164–222、786–935，autocomplete-host.ts 9–34，core.ts 51–61，beluga-term.rs 275–296 证实事件通知、Protobuf JSON 请求、手写 Rust 分发和 PTY 队列。SchemeSettings.tsx 直接 invoke。未运行测试或独立复核。
