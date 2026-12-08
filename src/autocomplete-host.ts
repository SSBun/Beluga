import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { routeNotification } from "./bridge-contract";

const subscriptions = new Map<string, string>();
const status = await invoke<{ home: string; version: string }>("app_status");
Object.assign(window, { beluga: { quiet: true, constants: { home: status.home, version: status.version, os: "macos" }, settings: {} } });
const pending: unknown[] = [];
let receiver: ((message: unknown) => void) | undefined;
await listen<{ kind: string; value: unknown }>("autocomplete-notification", ({ payload }) => {
  for (const message of routeNotification(subscriptions, payload.kind, payload.value)) {
    if (receiver) receiver(message); else pending.push(message);
  }
});
Object.assign(window, {
  belugaRequest: async (request: Record<string, unknown>) => {
    const id = String(request.id);
    if (request.notificationRequest) {
      const value = request.notificationRequest as { subscribe?: boolean; type?: string };
      if (value.subscribe) subscriptions.set(id, value.type ?? "NOTIFICATION_TYPE_ALL");
      else subscriptions.clear();
      return { id, success: true };
    }
    return invoke("autocomplete_request", { request });
  },
  belugaLoadSpec: (path: string) => invoke<string>("load_spec", { path }),
});
const [{ receivedMessage }, { fromJson }, { ServerOriginatedMessageSchema }] = await Promise.all([
  import("../packages/api-bindings/dist/core.js"), import("@bufbuild/protobuf"), import("@beluga/proto/bridge"),
]);
receiver = (message) => receivedMessage(fromJson(ServerOriginatedMessageSchema, message as Parameters<typeof fromJson>[1]));
for (const message of pending) receiver(message);
await import("../packages/autocomplete/src/main");
await invoke("candidate_ready");
