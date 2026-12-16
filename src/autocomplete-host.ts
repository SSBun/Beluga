import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { routeNotification } from "./bridge-contract";

const subscriptions = new Map<string, string>();
const status = await invoke<{ home: string; version: string }>("app_status");
Object.assign(window, { beluga: { quiet: true, constants: { home: status.home, version: status.version, os: "macos" }, settings: {} } });
type HelpEntry = BelugaHelpNode & { path: string };
let helpRevision = 0;
async function loadHelp() {
  const revision = ++helpRevision;
  const [entries, scopes] = await Promise.all([
    invoke<Record<string, HelpEntry>>("cli_help", { action: "list" }).catch(() => ({})),
    invoke<[string, string, BelugaHelpNode][]>("extensions", { action: "scopes" }).catch(() => []),
  ]);
  if (revision !== helpRevision) return;
  const commands = new Map<string, BelugaHelpNode>();
  for (const [name, entry] of Object.entries(entries as Record<string, HelpEntry>)) {
    commands.set(name, entry);
    commands.set(entry.path, entry);
  }
  Object.assign(window, { belugaHelp: { revision, commands }, belugaExtensionScopes: scopes });
  window.dispatchEvent(new Event("beluga-help-changed"));
}
const pending: unknown[] = [];
let receiver: ((message: unknown) => void) | undefined;
await listen<{ kind: string; value: unknown }>("autocomplete-notification", ({ payload }) => {
  for (const message of routeNotification(subscriptions, payload.kind, payload.value)) {
    if (receiver) receiver(message); else pending.push(message);
  }
});
// Display-only. Keep SSH labels out of the local edit-buffer and parser APIs.
await listen<string | null>("ssh-panel", ({ payload }) => {
  window.dispatchEvent(new CustomEvent("beluga:ssh-panel", { detail: payload }));
});
await listen("cli-help-changed", () => void loadHelp());
await listen("extensions-changed", async () => {
  await loadHelp();
  window.dispatchEvent(new Event("beluga-extensions-changed"));
});
await loadHelp();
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
  belugaExamples: (page: string) => invoke<[string, string, string[]][]>("command_examples", { page }),
  belugaCopyExample: (page: string, index: number) => invoke<void>("copy_example", { page, index }),
  belugaManual: (page: string, option: string | null) => invoke<string | null>("manual_excerpt", { page, option }),
  belugaLoadSpec: (path: string) => invoke<string>("load_spec", { path }),
});
const [{ receivedMessage }, { fromJson }, { ServerOriginatedMessageSchema }] = await Promise.all([
  import("../packages/api-bindings/dist/core.js"), import("@bufbuild/protobuf"), import("@beluga/proto/bridge"),
]);
receiver = (message) => receivedMessage(fromJson(ServerOriginatedMessageSchema, message as Parameters<typeof fromJson>[1]));
for (const message of pending) receiver(message);
// React mounts asynchronously. Replay only after the buffer handler is registered.
window.addEventListener("beluga:buffer-ready", () => void invoke("candidate_ready"), { once: true });
// Vite can export its preload helper from this entry. Let the entry finish
// evaluating before the panel imports that helper back from it.
void import("../packages/autocomplete/src/main");
