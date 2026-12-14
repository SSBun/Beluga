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
await listen("snippets-changed", () => window.dispatchEvent(new Event("beluga-snippets-changed")));
await listen("history-changed", () => window.dispatchEvent(new Event("beluga-history-changed")));
Object.assign(window, {
  smartCompletion: {
    applySnippet: (session: string, input: string, trigger: string, template: string) => invoke("apply_snippet", { session, input, trigger, template }),
    snippets: (session: string, input: string) => invoke("smart_candidates", { source: "snippet", session, input }),
    query: (source: string, session: string, input: string) => invoke("smart_candidates", { source, session, input }),
    accept: (command: string) => invoke("accept_history", { command }),
  },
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
