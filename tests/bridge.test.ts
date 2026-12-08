import { describe, expect, it } from "vitest";
import { routeNotification, requestEnvelope } from "../src/bridge-contract";
import { fromJson } from "@bufbuild/protobuf";
import { ServerOriginatedMessageSchema } from "@aws/amazon-q-developer-cli-proto/fig";

describe("Tauri 与旧补全协议", () => {
  it("保留请求编号及明确的会话，不使用全局默认终端", () => {
    expect(requestEnvelope(7n, "insertTextRequest", { terminalSessionId: "one", text: "abc" }))
      .toEqual({ id: "7", insertTextRequest: { terminalSessionId: "one", text: "abc" } });
  });
  it("只向订阅相应通知的请求投递，保留各自编号", () => {
    const subscriptions = new Map([["1", "NOTIFICATION_TYPE_NOTIFY_ON_EDITBUFFFER_CHANGE"], ["2", "NOTIFICATION_TYPE_NOTIFY_ON_SETTINGS_CHANGE"]]);
    expect(routeNotification(subscriptions, "editBufferNotification", { buffer: "git " }))
      .toEqual([{ id: "1", notification: { editBufferNotification: { buffer: "git " } } }]);
  });
  it("原生编辑缓冲区通知能通过原版 protobuf schema", () => {
    const message = fromJson(ServerOriginatedMessageSchema, { id: "3", notification: { editBufferNotification: {
      buffer: "git 中", cursor: 5, sessionId: "one", context: { sessionId: "one", shellPath: "/bin/zsh", processName: "zsh", terminal: "Apple_Terminal", currentWorkingDirectory: "/tmp", environmentVariables: [{ key: "PATH", value: "/usr/bin" }] },
    } } });
    expect(message.submessage?.case).toBe("notification");
  });
  it("取消订阅后不再接收消息", () => {
    const subscriptions = new Map([["1", "NOTIFICATION_TYPE_NOTIFY_ON_EDITBUFFFER_CHANGE"]]);
    subscriptions.delete("1");
    expect(routeNotification(subscriptions, "editBufferNotification", {})).toEqual([]);
  });
});
