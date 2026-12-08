# Beluga 消息协议

`bridge.proto` 定义候选界面和 Tauri 宿主之间的请求、响应和通知。候选界面使用 protobuf 生成的类型和 JSON 编码，通过 Tauri 调用宿主。`common.proto` 定义共享的消息类型。其余 schema 随源码保留，当前本地 zsh 集成使用 Unix socket 上的 JSON 消息。

更新 schema 后，在仓库根目录运行 `pnpm --filter @beluga/proto build` 生成 TypeScript 类型。消息编号保持稳定。
