import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { remoteCompletions, type RemoteExtension } from "@beluga/autocomplete-parser";

type Query = { id: string; words: string[]; extension?: RemoteExtension };
type Result = NonNullable<Awaited<ReturnType<typeof remoteCompletions>>>;

// Opaque per-response keys keep metadata separate from executable inputs and
// from the local parser cache. Only static names go back over the SSH channel.
const metadata = new Map<string, Result["items"]>();
export const remoteItem = (id: string, name: string) => metadata.get(id)?.get(name);

export async function listenForRemoteSpecs() {
  return listen<Query>("ssh-spec", async ({ payload: { id, words, extension } }) => {
    const result = await remoteCompletions(words, extension).catch(() => undefined);
    if (result) {
      metadata.set(id, result.items);
      if (metadata.size > 64) metadata.delete(metadata.keys().next().value!);
    }
    const sshSpecResponse = { id, source: result?.source, names: [...(result?.items.keys() ?? [])] };
    await invoke("autocomplete_request", { request: { id, sshSpecResponse } });
  });
}
