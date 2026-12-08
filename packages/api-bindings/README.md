# Beluga 应用通信

此包将候选界面的请求和订阅转换为 Beluga 宿主使用的消息。消息定义保存在 [proto](../../proto/README.md)。`src/core.ts` 通过 `src/autocomplete-host.ts` 提供的入口发送请求，收到宿主响应后按请求编号分发。`src/notifications.ts` 负责按通知类型管理订阅。

修改消息字段后，先构建 `@beluga/proto`，再构建此包。项目根目录的 `pnpm build` 会按依赖顺序执行。
