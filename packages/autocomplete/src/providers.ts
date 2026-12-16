import { useEffect } from "react";
import type { Suggestion } from "@beluga/shared/internal";
import type { AutocompleteState } from "./state/types";

type Candidate = { name: string; description: string; priority: number };
type Source = "extension" | "project" | "history" | "snippet";
declare global {
  interface Window {
    smartCompletion?: {
      query(
        source: Source,
        session: string,
        input: string,
      ): Promise<Candidate[]>;
      snippets(
        session: string,
        input: string,
      ): Promise<{ name: string; title: string; template: string }[]>;
      applySnippet(session: string, input: string, trigger: string, template: string): Promise<void>;
      accept(command: string): Promise<void>;
    };
  }
}
export type Batch = { key: string; source: Source; items: Suggestion[] };
type Context = { input: string; session: string; history: boolean };
interface CompletionProvider {
  id: Source;
  matches(context: Context): boolean;
  provideCompletions(
    context: Context,
    signal: AbortSignal,
  ): Promise<Suggestion[]>;
}
function nativeProvider(id: "extension" | "project" | "history"): CompletionProvider {
  return {
    id,
    matches: ({ input, history }) =>
      id === "extension" || (id === "project"
        ? input.includes(" ")
        : history && input.trim().length > 0),
    async provideCompletions({ input, session }, signal) {
      const rows = await window.smartCompletion!.query(id, session, input);
      if (signal.aborted) return [];
      return rows.map((row) => ({
        ...row,
        ...(id === "project" ? { projectFile: true } : {}),
        type: id === "history" ? "history" : "arg",
        insertValue: row.name,
      }));
    },
  };
}
type SnippetItem = Suggestion & {
  snippetSession: string;
  snippetInput: string;
  snippetTemplate: string;
  snippetTrigger: string;
  insertValue: string;
};
export function isSnippet(item: Suggestion): item is SnippetItem {
  return (
    "snippetSession" in item &&
    "snippetInput" in item &&
    typeof item.insertValue === "string"
  );
}
const snippetProvider: CompletionProvider = {
  id: "snippet",
  matches: ({ input }) => /^[A-Za-z0-9_.-]{1,64}$/.test(input),
  async provideCompletions({ input, session }, signal) {
    const rows = await window.smartCompletion!.snippets(session, input);
    if (signal.aborted) return [];
    return rows.map(
      ({ name, title, template }): SnippetItem => ({
        snippetSession: session,
        snippetInput: input,
        snippetTemplate: template,
        snippetTrigger: name,
        type: "arg",
        name,
        displayName: `${name}  ·  ${title}`,
        icon: "⚡",
        description: template,
        insertValue: template.replace("${0}", "{cursor}"),
        shouldAddSpace: false,
      }),
    );
  },
};
const providers = [
  snippetProvider,
  nativeProvider("extension"),
  nativeProvider("project"),
  nativeProvider("history"),
];

// Exact snippet triggers must not go through the command auto-execute conversion.
export function matchingSnippets(state: AutocompleteState) {
  const key = contextKey(state.terminalState);
  return (
    state.providerBatches.find(
      (batch) => batch.source === "snippet" && batch.key === key,
    )?.items ?? []
  );
}
export function contextKey(state: AutocompleteState["terminalState"]) {
  return JSON.stringify([
    state.shellContext?.sessionId,
    state.cwd,
    state.buffer,
    state.cursorLocation,
  ]);
}
export function useProviders(
  { terminalState, setProviderBatches, settings }: AutocompleteState,
  disabledKey: keyof AutocompleteState["settings"],
) {
  const { buffer: input, cursorLocation, cwd, shellContext } = terminalState;
  const session = shellContext?.sessionId;
  const key = contextKey(terminalState);
  const history = !settings[disabledKey];
  useEffect(() => {
    if (!window.smartCompletion) return;
    let controller: AbortController | undefined;
    let timer: number | undefined;
    const refresh = () => {
      controller?.abort();
      clearTimeout(timer);
      setProviderBatches([]);
      if (
        !session ||
        !cwd ||
        !input ||
        input.length > 4096 ||
        cursorLocation !== input.length
      )
        return;
      controller = new AbortController();
      const { signal } = controller;
      const context = { input, session, history };
      const batches: Batch[] = [];
      timer = window.setTimeout(() => {
        for (const provider of providers) {
          if (!provider.matches(context)) continue;
          void provider
            .provideCompletions(context, signal)
            .then((items) => {
              if (signal.aborted || !items.length) return;
              batches.push({ source: provider.id, key, items });
              setProviderBatches([...batches]);
            })
            .catch(() => {
              /* Keep other sources available. */
            });
        }
      }, 20);
    };
    refresh();
    window.addEventListener("beluga-extensions-changed", refresh);
    window.addEventListener("beluga-snippets-changed", refresh);
    window.addEventListener("beluga-history-changed", refresh);
    return () => {
      clearTimeout(timer);
      controller?.abort();
      window.removeEventListener("beluga-extensions-changed", refresh);
      window.removeEventListener("beluga-snippets-changed", refresh);
      window.removeEventListener("beluga-history-changed", refresh);
    };
  }, [key, session, input, cursorLocation, cwd, history, setProviderBatches]);
}

export function mergeProviders(
  state: AutocompleteState,
  existing: Suggestion[],
  historyOnly: boolean,
) {
  const key = contextKey(state.terminalState);
  const { searchTerm } = state.parserResult;
  const { buffer } = state.terminalState;
  const prefix = buffer.slice(0, buffer.length - searchTerm.length);
  const merged = [...existing];
  const names = new Map<string, number>();
  existing.forEach(({ name }, index) => {
    for (const value of Array.isArray(name) ? name : [name])
      if (value) names.set(value, index);
  });
  for (const batch of state.providerBatches) {
    if (
      batch.source === "snippet" ||
      batch.key !== key ||
      (historyOnly && batch.source !== "history")
    )
      continue;
    for (const item of batch.items) {
      const fromHistory = batch.source === "history";
      const full = fromHistory ? item.insertValue?.trimEnd() : item.insertValue;
      if (!full) continue;
      if (
        fromHistory &&
        (!buffer.endsWith(searchTerm) ||
          !full.startsWith(buffer) ||
          !full.slice(buffer.length).trim() ||
          /["'\\`]/.test(buffer))
      )
        continue;
      const name = fromHistory ? full.slice(prefix.length) : full;
      if (fromHistory && !name.trim()) continue;
      const index = names.get(name);
      if (index === undefined) {
        names.set(name, merged.length);
        merged.push({ ...item, name, insertValue: name });
      } else {
        const prev = merged[index];
        merged[index] = {
          ...prev,
          priority: Math.max(prev.priority ?? 0, item.priority ?? 0),
        };
      }
    }
  }
  return merged;
}
