import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useLanguage, type Message } from "./i18n";
import { CliHelpSettings } from "./CliHelpSettings";
import { ExtensionHelp } from "./ExtensionHelp";
import "./extensions.css";

type Rule = {
  name: string;
  description?: string;
  suggestions?: string[];
  source?: "files" | "folders";
  subcommands?: Rule[];
  options?: Rule[];
};
type Entry = {
  enabled: boolean;
  project: string;
  directory: boolean;
  rule: Rule;
};
const catalog = Object.values(
  import.meta.glob<Rule>("../extensions/*.json", {
    eager: true,
    import: "default",
  }),
);
const entry = (rule: Rule, enabled = false): Entry => ({
  rule,
  enabled,
  project: "",
  directory: false,
});
const request = <T,>(action: string, data?: unknown) =>
  invoke<T>("extensions", { action, data });
function parse(text: string): Rule {
  try {
    const value = JSON.parse(text);
    // Keep untrusted JSON out of the recursive editor until the shape is known.
    let remaining = 512;
    function check(r: Rule, depth: number): boolean {
      return (
        --remaining >= 0 &&
        depth <= 6 &&
        !!r &&
        typeof r.name === "string" &&
        Object.keys(r).every((k) =>
          [
            "name",
            "description",
            "source",
            "subcommands",
            "options",
            "suggestions",
          ].includes(k),
        ) &&
        (r.description === undefined || typeof r.description === "string") &&
        (r.source === undefined ||
          r.source === "files" ||
          r.source === "folders") &&
        (r.suggestions === undefined ||
          (Array.isArray(r.suggestions) &&
            r.suggestions.every((x) => typeof x === "string"))) &&
        [r.options, r.subcommands].every(
          (xs) =>
            xs === undefined ||
            (Array.isArray(xs) && xs.every((x) => check(x, depth + 1))),
        )
      );
    }
    if (check(value, 0)) return value;
  } catch {
    /* Use the same translated validation message for malformed JSON. */
  }
  throw new Error("extInvalid");
}
function RuleFields({
  rule,
  change,
  depth = 0,
  option = false,
}: {
  rule: Rule;
  change: (r: Rule) => void;
  depth?: number;
  option?: boolean;
}) {
  const { t } = useLanguage();
  const patch = (p: Partial<Rule>) => change({ ...rule, ...p });
  return (
    <div className="ext-fields">
      <div className="ext-grid">
        <label>
          {t(option ? "extOption" : depth ? "extSub" : "docCommand")}
          <input
            spellCheck={false}
            value={rule.name}
            onChange={(e) => patch({ name: e.target.value })}
          />
        </label>
        <label>
          {t("extDesc")}
          <input
            value={rule.description ?? ""}
            onChange={(e) => patch({ description: e.target.value })}
          />
        </label>
        <label>
          {t("extValues")}
          <textarea
            rows={2}
            spellCheck={false}
            value={rule.suggestions?.join("\n") ?? ""}
            onChange={(e) => patch({ suggestions: e.target.value.split("\n") })}
          />
        </label>
        <label>
          {t("extSource")}
          <select
            value={rule.source ?? ""}
            onChange={(e) =>
              patch({ source: (e.target.value as Rule["source"]) || undefined })
            }
          >
            <option value="">{t("extNone")}</option>
            <option value="files">{t("file")}</option>
            <option value="folders">{t("folder")}</option>
          </select>
        </label>
      </div>
      {!option &&
        (["subcommands", "options"] as const).map((key) => {
          const children = rule[key] ?? [];
          return (
            <React.Fragment key={key}>
              {children.map((child, i) => (
                <details
                  className="ext-child"
                  key={i}
                  ref={(el) => {
                    if (el && !child.name) el.open = true;
                  }}
                >
                  <summary>
                    {child.name ||
                      t(key === "options" ? "extOption" : "extSub")}
                  </summary>
                  <RuleFields
                    option={key === "options"}
                    depth={depth + 1}
                    rule={child}
                    change={(r) =>
                      patch({
                        [key]: children.map((c, j) => (i === j ? r : c)),
                      })
                    }
                  />
                  <button
                    className="text-button ext-danger"
                    onClick={() =>
                      patch({ [key]: children.filter((_, j) => i !== j) })
                    }
                  >
                    {t("delete")}
                  </button>
                </details>
              ))}
              {depth < 6 && (
                <button
                  className="text-button"
                  onClick={() => patch({ [key]: [...children, { name: "" }] })}
                >
                  {t(key === "options" ? "extAddOption" : "extAddSub")}
                </button>
              )}
            </React.Fragment>
          );
        })}
    </div>
  );
}

export function ExtensionSettings({ directories }: { directories: string[] }) {
  const { t } = useLanguage();
  const [entries, setEntries] = useState<Entry[]>();
  const [draft, setDraft] = useState<Entry>();
  const [index, setIndex] = useState(-1);
  const [raw, setRaw] = useState<string>();
  const [remove, setRemove] = useState<number>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<Message["key"]>();
  const [path, setPath] = useState("");
  const file = useRef<HTMLInputElement>(null);
  useEffect(() => {
    let active = true;
    request<Entry[]>("list")
      .then((x) => {
        if (active) setEntries(x);
      })
      .catch(() => {
        if (active) setError("extStorage");
      });
    return () => {
      active = false;
    };
  }, []);
  function edit(value?: Entry, i = -1) {
    setDraft(value);
    setIndex(i);
    setRaw(undefined);
    setError(undefined);
    setPath("");
    setRemove(undefined);
    document.getElementById("settings-content")?.scrollTo(0, 0);
  }
  async function run(fn: () => Promise<void>) {
    setBusy(true);
    setError(undefined);
    setPath("");
    try {
      await fn();
    } catch (e) {
      const key = e instanceof Error ? e.message : String(e);
      setError(
        key === "extInvalid" ||
          key === "extDuplicate" ||
          key === "absoluteProject"
          ? key
          : "extStorage",
      );
    } finally {
      setBusy(false);
    }
  }
  async function save(next: Entry[]) {
    setEntries(await invoke<Entry[]>("extensions", { action: "save", data: next, expected: entries }));
    edit();
  }
  const feedback = error && (
    <div role="alert" className="feedback error">
      {t(error)}
    </div>
  );
  if (!entries) return feedback || <p>{t("loading")}</p>;
  if (draft)
    return (
      <fieldset disabled={busy} className="ext-page ext-form">
        <div className="ext-bar">
          <button
            className="button"
            onClick={() =>
              void run(async () => {
                if (raw === undefined)
                  setRaw(JSON.stringify(draft.rule, null, 2));
                else {
                  setDraft({ ...draft, rule: parse(raw) });
                  setRaw(undefined);
                }
              })
            }
          >
            {raw === undefined ? t("extJson") : t("extVisual")}
          </button>
          <ExtensionHelp />
          <span />
          <button className="button" onClick={() => edit()}>
            {t("cancel")}
          </button>
          <button
            className="button accent"
            onClick={() =>
              void run(async () => {
                const next = {
                  ...draft,
                  project: draft.project.trim(),
                  rule: raw === undefined ? draft.rule : parse(raw),
                };
                const normalized = JSON.parse(
                  JSON.stringify(next.rule, (key, value) =>
                    key === "suggestions" && Array.isArray(value)
                      ? value.filter(Boolean)
                      : value,
                  ),
                );
                next.rule = parse(JSON.stringify(normalized));
                await save(
                  index < 0
                    ? [...entries, next]
                    : entries.map((x, i) => (i === index ? next : x)),
                );
              })
            }
          >
            {t("save")}
          </button>
        </div>
        {feedback}
        <div className="ext-body" key={raw === undefined ? "visual" : "json"}>
          <div className="setting-group ext-editor">
            {raw === undefined ? (
              <RuleFields
                rule={draft.rule}
                change={(rule) => setDraft({ ...draft, rule })}
              />
            ) : (
              <textarea
                aria-label={t("extJson")}
                className="ext-json"
                spellCheck={false}
                value={raw}
                onChange={(e) => setRaw(e.target.value)}
              />
            )}
          </div>
          <div className="setting-group ext-editor">
            <label>
              {t("projectRoot")}
              <input
                list="ext-dirs"
                placeholder={t("globalScope")}
                value={draft.project}
                onChange={(e) =>
                  setDraft({ ...draft, project: e.target.value })
                }
              />
            </label>
            <datalist id="ext-dirs">
              {Array.from(new Set(directories)).map((d) => (
                <option key={d} value={d} />
              ))}
            </datalist>
            <p>{t("extProjectHint")}</p>
            <label className="ext-check">
              <input
                type="checkbox"
                checked={draft.directory}
                onChange={(e) =>
                  setDraft({ ...draft, directory: e.target.checked })
                }
              />
              {t("extAccess")}
            </label>
            <label className="ext-check">
              <input
                type="checkbox"
                checked={draft.enabled}
                onChange={(e) =>
                  setDraft({ ...draft, enabled: e.target.checked })
                }
              />
              {t("enabled")}
            </label>
          </div>
        </div>
      </fieldset>
    );
  return (
    <>
      <fieldset disabled={busy} className="ext-page">
        <div className="ext-bar">
          <h2>{t("extLocal")}</h2>
          <ExtensionHelp />
          <span />
          <input
            hidden
            type="file"
            accept=".json,application/json"
            ref={file}
            onChange={(e) => {
              const input = e.target.files?.[0];
              e.target.value = "";
              if (input)
                void run(async () => {
                  if (input.size > 2097152) throw new Error("extInvalid");
                  edit(entry(parse(await input.text())));
                });
            }}
          />
          <button className="button" onClick={() => file.current?.click()}>
            {t("importJson")}
          </button>
          <button
            className="button accent"
            onClick={() => edit(entry({ name: "" }, true))}
          >
            {t("extNew")}
          </button>
        </div>
        {feedback}
        {path && (
          <div role="status" className="feedback">
            {t("exportedTo", { path })}
          </div>
        )}
        <div className="setting-group">
          {!entries.length && (
            <div className="ext-empty">
              <strong>{t("extEmpty")}</strong>
              <p>{t("extStart")}</p>
            </div>
          )}
          {entries.map((item, i) => (
            <div className="setting-row" key={i}>
              <div className="setting-copy">
                <h3>{item.rule.name}</h3>
                <p>{item.project || t("globalScope")}</p>
              </div>
              {remove === i ? (
                <>
                  <button
                    className="button"
                    onClick={() => setRemove(undefined)}
                  >
                    {t("cancel")}
                  </button>
                  <button
                    className="button ext-danger"
                    onClick={() =>
                      void run(() => save(entries.filter((_, j) => i !== j)))
                    }
                  >
                    {t("confirmDelete")}
                  </button>
                </>
              ) : (
                <>
                  <button className="text-button" onClick={() => edit(item, i)}>
                    {t("edit")}
                  </button>
                  <button
                    className="text-button"
                    onClick={() =>
                      void run(async () =>
                        setPath(await request<string>("export", i)),
                      )
                    }
                  >
                    {t("exportJson")}
                  </button>
                  <button
                    className="text-button ext-danger"
                    onClick={() => setRemove(i)}
                  >
                    {t("delete")}
                  </button>
                  <button
                    role="switch"
                    aria-label={`${item.rule.name} · ${item.project || t("globalScope")}`}
                    aria-checked={item.enabled}
                    className={"switch" + (item.enabled ? " is-on" : "")}
                    onClick={() =>
                      void run(() =>
                        save(
                          entries.map((x, j) =>
                            i === j ? { ...x, enabled: !x.enabled } : x,
                          ),
                        ),
                      )
                    }
                  >
                    <span />
                  </button>
                </>
              )}
            </div>
          ))}
        </div>
        <h2>{t("extCatalog")}</h2>
        <div className="setting-group">
          {catalog.map((rule) => (
            <div key={rule.name} className="setting-row">
              <div className="ext-glyph" aria-hidden="true">
                ›_
              </div>
              <div className="setting-copy">
                <h3>{rule.name}</h3>
                <p>
                  {[...(rule.subcommands ?? []), ...(rule.options ?? [])]
                    .map((r) => r.name)
                    .join("  ·  ")}
                </p>
              </div>
              <button className="button" onClick={() => edit(entry(rule))}>
                {t("extReview")}
              </button>
            </div>
          ))}
        </div>
        <p>{t("extHint")}</p>
      </fieldset>
      <CliHelpSettings />
    </>
  );
}
