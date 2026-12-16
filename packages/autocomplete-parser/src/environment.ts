import { convertSubcommand, initializeDefault } from "@fig/autocomplete-shared";
import { getSetting, SETTINGS } from "@beluga/api-bindings-wrappers";
import type { Subcommand } from "@beluga/shared/internal";
import { makeArray } from "@beluga/shared/utils";
import { importBundledSpec, isDiffVersionedSpec, publicSpecExists } from "./loadHelpers.js";
import { loadSubcommandCached } from "./loadSpec.js";
import { DisabledSpecError } from "./errors.js";

// The environment owns resolution. A remote request cannot supply a local
// path, shell context, trusted CLI or an executable generator callback.
export interface CompletionEnvironment<Args extends unknown[]> {
  readonly type: "local" | "ssh";
  load(...args: Args): Promise<Subcommand | undefined>;
}
export const localEnvironment = {
  type: "local", load: loadSubcommandCached,
} satisfies CompletionEnvironment<Parameters<typeof loadSubcommandCached>>;

interface Rule {
  name: string;
  description?: string;
  subcommands?: Rule[];
  options?: Rule[];
  suggestions?: string[];
  source?: "files" | "folders";
}
export type RemoteExtension = { rule: Rule };

// Local directory consent does not grant an extension access to a remote host.
function argument(rule: Rule): Fig.Arg | undefined {
  if (!rule.source && !rule.suggestions?.length) return undefined;
  return { suggestions: rule.suggestions };
}

function merge(base: Fig.Subcommand, rule: Rule): Fig.Subcommand {
  const subcommands = [...(base.subcommands ?? [])];
  for (const child of rule.subcommands ?? []) {
    const index = subcommands.findIndex(s => makeArray(s.name).includes(child.name));
    if (index < 0) subcommands.push(merge({ name: child.name }, child));
    else subcommands[index] = merge(subcommands[index], child);
  }
  const options = [...(base.options ?? [])];
  for (const opt of rule.options ?? []) {
    const index = options.findIndex(o => makeArray(o.name).includes(opt.name));
    const current = options[index] ?? { name: opt.name };
    const next = { ...current, description: opt.description || current.description,
      args: argument(opt) ?? current.args };
    if (index < 0) options.push(next);
    else options[index] = next;
  }
  return { ...base, description: rule.description || base.description, subcommands, options,
    args: argument(rule) ?? base.args };
}

export const sshEnvironment: CompletionEnvironment<[string, RemoteExtension?]> & { type: "ssh" } = {
  type: "ssh",
  async load(name, extension) {
    if (!/^[a-zA-Z0-9_][a-zA-Z0-9_.+-]{0,89}$/.test(name)) return;
    if (getSetting<string[]>(SETTINGS.DISABLE_FOR_COMMANDS, []).includes(name)) {
      throw new DisabledSpecError("Disabled completion spec");
    }
    let base: Fig.Subcommand | undefined;
    if (await publicSpecExists(name)) {
      const path = await isDiffVersionedSpec(name) ? `${name}/index` : name;
      const spec = (await importBundledSpec(path)).default;
      // Never resolve a version, run generateSpec, or follow loadSpec here.
      if (typeof spec === "object" && spec && "name" in spec) base = spec;
    }
    if (extension?.rule.name === name) base = merge(base ?? { name }, extension.rule);
    return base ? convertSubcommand(base, initializeDefault) : undefined;
  },
};
