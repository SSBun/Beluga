import logger, { Logger } from "loglevel";
import * as semver from "semver";
import { ensureTrailingSlash, withTimeout } from "@beluga/shared/utils";
import { executeCommand, fread, isInDevMode } from "@beluga/api-bindings-wrappers";
import z from "zod";
import { MOST_USED_SPECS } from "./constants.js";
import { LoadLocalSpecError, MissingSpecError } from "./errors.js";

export type SpecFileImport =
  | { default: Fig.Spec; getVersionCommand?: Fig.GetVersionCommand }
  | { default: Fig.Subcommand; versions: Fig.VersionDiffMap };

const stringImportCache = new Map<string, Promise<SpecFileImport>>();

export async function importString(source: string): Promise<SpecFileImport> {
  const cached = stringImportCache.get(source);
  if (cached) return cached;
  const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
  try {
    const pending = import(/* @vite-ignore */ url);
    stringImportCache.set(source, pending);
    return await pending;
  } catch (error) {
    stringImportCache.delete(source);
    throw error;
  } finally {
    URL.revokeObjectURL(url);
  }
}

export async function importSpecFromFile(
  name: string,
  path: string,
  localLogger: Logger = logger,
): Promise<SpecFileImport> {
  const read = async (fullPath: string) => {
    localLogger.info(`Loading spec from ${fullPath}`);
    const contents = await fread(fullPath).catch(() => "");
    if (!contents) throw new LoadLocalSpecError(`Failed to read file: ${fullPath}`);
    return contents;
  };
  const base = `${ensureTrailingSlash(path)}${name}`;
  const source = await read(`${base}.js`).catch(() => read(`${base}/index.js`));
  return importString(source);
}

async function readBundledSpec(path: string): Promise<string> {
  if (!window.belugaLoadSpec) throw new MissingSpecError("No bundled spec loader");
  return window.belugaLoadSpec(path);
}

export async function importBundledSpec(name: string): Promise<SpecFileImport> {
  return importString(await readBundledSpec(`${name}.js`));
}

// Explicit development override only. Production lookups use the embedded index.
export async function importFromLocalhost<T = SpecFileImport>(
  name: string,
  port: number | string,
): Promise<T> {
  return withTimeout(
    20000,
    import(/* @vite-ignore */ `http://localhost:${port}/${name}.js`),
  );
}

const cachedCLIVersions: Record<string, string | undefined> = {};

export const getCachedCLIVersion = (key: string) =>
  cachedCLIVersions[key] ?? null;

export async function getVersionFromFullFile(specData: SpecFileImport, name: string) {
  if (typeof specData.default !== "function") return undefined;
  try {
    const storageKey = `cliVersion-${name}`;
    const version = getCachedCLIVersion(storageKey);
    if (!isInDevMode() && version !== null) return version;
    if ("getVersionCommand" in specData && specData.getVersionCommand) {
      const newVersion = await specData.getVersionCommand(executeCommand);
      cachedCLIVersions[storageKey] = newVersion;
      return newVersion;
    }
    const result = await executeCommand({ command: name, args: ["--version"] });
    const detected = semver.clean(result.stdout);
    if (detected) {
      cachedCLIVersions[storageKey] = detected;
      return detected;
    }
  } catch {
    // A versioned spec can still select its default version.
  }
  return undefined;
}

const indexSchema = z.object({
  completions: z.array(z.string()),
  diffVersionedCompletions: z.array(z.string()),
});

async function loadIndex() {
  const index = indexSchema.parse(JSON.parse(await readBundledSpec("index.json")));
  return {
    completions: new Set(index.completions),
    diffVersionedSpecs: new Set(index.diffVersionedCompletions),
  };
}

let indexRequest: ReturnType<typeof loadIndex> | undefined;

export function clearSpecIndex() {
  indexRequest = undefined;
}

function bundledIndex() {
  indexRequest ??= loadIndex().catch(() => {
    clearSpecIndex();
    return { completions: new Set<string>(), diffVersionedSpecs: new Set<string>() };
  });
  return indexRequest;
}

export async function publicSpecExists(name: string): Promise<boolean> {
  return (await bundledIndex()).completions.has(name);
}

export async function isDiffVersionedSpec(name: string): Promise<boolean> {
  return (await bundledIndex()).diffVersionedSpecs.has(name);
}

export async function preloadSpecs(): Promise<SpecFileImport[]> {
  const { completions, diffVersionedSpecs } = await bundledIndex();
  const requests = MOST_USED_SPECS.filter((name) => completions.has(name)).map(
    (name) => importBundledSpec(diffVersionedSpecs.has(name) ? `${name}/index` : name),
  );
  return (await Promise.allSettled(requests)).flatMap((result) =>
    result.status === "fulfilled" ? [result.value] : [],
  );
}
