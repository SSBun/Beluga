import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ErrorFeedback, useLanguage, type Message } from "./i18n";
import { TemplateEditor } from "./TemplateEditor";
import "./snippets.css";

type Snippet = {
  id: string;
  name: string;
  trigger: string;
  template: string;
  enabled: boolean;
  project: string | null;
};
const empty = (): Snippet => ({
  id: crypto.randomUUID(),
  name: "",
  trigger: "",
  template: "",
  enabled: true,
  project: null,
});
const read = () => invoke<Snippet[]>("snippets", { action: "list" });

// Native validation errors are strings. Keep unknown diagnostics out of the primary message.
function validationMessage(error: string): Message | undefined {
  const duplicate = "Duplicate trigger in the same scope: ";
  if (error.startsWith(duplicate)) {
    return { key: "duplicateTrigger", values: { trigger: error.slice(duplicate.length) } };
  }
  switch (error) {
    case "fileTooLarge":
    case "invalidImport":
      return { key: error };
    case "A maximum of 1,000 snippets is supported.":
      return { key: "snippetLimit" };
    case "Check the snippet name and unique ID.":
      return { key: "snippetIdentity" };
    case "Use letters A–Z, numbers, dots, hyphens or underscores in triggers.":
      return { key: "invalidTrigger" };
    case "Choose an absolute project folder path.":
      return { key: "absoluteProject" };
    case "Use a single-line command with at most one ${0} cursor marker and no control characters.":
      return { key: "invalidTemplate" };
  }
}

export function SnippetSettings({ directories, historyDraft, consumeDraft }: {
  directories: string[];
  historyDraft?: { command: string };
  consumeDraft: () => void;
}) {
  const { t } = useLanguage();
  const [items, setItems] = useState<Snippet[]>();
  const [draft, setDraft] = useState<Snippet>();
  const [filter, setFilter] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [message, setMessage] = useState<Message>();
  const validation = validationMessage(error);
  const [deleting, setDeleting] = useState("");
  const file = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (!historyDraft || draft || busy) return;
    const template = historyDraft.command;
    setDraft({ ...empty(), name: Array.from(template).slice(0, 50).join(""), template });
    setError("");
    setMessage(undefined);
    setDeleting("");
    consumeDraft();
  }, [historyDraft, draft, busy, consumeDraft]);
  useEffect(() => {
    let active = true;
    void read().then(
      (rows) => {
        if (active) setItems(rows);
      },
      (e) => {
        if (active) setError(String(e));
      },
    );
    return () => {
      active = false;
    };
  }, []);
  async function run(work: () => Promise<void>) {
    setBusy(true);
    setError("");
    setMessage(undefined);
    try {
      await work();
    } catch (e) {
      setError(String(e));
    } finally {
      setBusy(false);
    }
  }
  async function save(next: Snippet[]) {
    const stored = await invoke<Snippet[]>("snippets", {
      action: "save",
      items: next,
      expected: items,
    });
    setItems(stored);
    setDraft(undefined);
    setDeleting("");
  }
  function edit(item?: Snippet) {
    setDraft(item);
    setDeleting("");
    setError("");
    setMessage(undefined);
  }
  async function importFile(input: File) {
    if (input.size > 16 * 1024 * 1024) return setError("fileTooLarge");
    const contents = await input.text();
    let data: unknown;
    try {
      data = JSON.parse(contents);
    } catch {
      return setError("invalidImport");
    }
    if (!Array.isArray(data) || data.length > 1000) return setError("invalidImport");
    // Imported records never overwrite an existing ID or execute during import.
    const additions = data.map((row) => ({ ...row, id: crypto.randomUUID() }));
    await save([...(items ?? []), ...additions]);
    setFilter("");
    setMessage({ key: "importedCount", values: { count: data.length } });
  }
  const query = filter.trim().toLowerCase();
  const matches =
    items?.filter((s) =>
      [s.name, s.trigger, s.template, s.project].some((value) =>
        value?.toLowerCase().includes(query),
      ),
    ) ?? [];
  const folders = Array.from(new Set(matches.map((s) => s.project))).sort(
    (a, b) => (a ?? "").localeCompare(b ?? ""),
  );
  const editing = items?.some((s) => s.id === draft?.id);
  return (
    <section className="snippets">
      {historyDraft && draft && <p className="feedback" role="status">{t("historyDraftPending")}</p>}
      {validation ? (
        <p className="feedback error" role="alert">{t(validation.key, validation.values)}</p>
      ) : error && <ErrorFeedback error={error} />}
      {message && (
        <p className="feedback" role="status">
          {t(message.key, message.values)}
        </p>
      )}
      {!items ? (
        !error && <p>{t("loading")}</p>
      ) : draft ? (
        <form
          onSubmit={(e) => {
            e.preventDefault();
            const next = {
              ...draft,
              name: draft.name.trim(),
              project: draft.project?.trim().replace(/\/+$/, "") ?? null,
            };
            void run(async () => {
              await save(
                editing
                  ? items.map((s) => (s.id === next.id ? next : s))
                  : [...items, next],
              );
              setFilter("");
            });
          }}
        >
          <h2>
            {editing
              ? t("editSnippet")
              : t("newSnippet")}
          </h2>
          <fieldset className="setting-group" disabled={busy}>
            <label>
              {t("snippetName")}
              <input
                autoFocus
                required
                maxLength={128}
                value={draft.name}
                placeholder={t("snippetExample")}
                onChange={(e) => setDraft({ ...draft, name: e.target.value })}
              />
            </label>
            <label>
              {t("trigger")}
              <input
                required
                maxLength={64}
                pattern={String.raw`[A-Za-z0-9_.\-]+`}
                value={draft.trigger}
                spellCheck={false}
                autoCapitalize="off"
                placeholder="gc"
                onChange={(e) =>
                  setDraft({ ...draft, trigger: e.target.value })
                }
              />
            </label>
            <TemplateEditor value={draft.template} onChange={(template) => setDraft({ ...draft, template })} />
            <p>
              {t("templateHint")}
            </p>
            <label>
              {t("snippetScope")}
              <select
                className="language-select"
                value={draft.project === null ? "global" : "project"}
                onChange={(e) =>
                  setDraft({
                    ...draft,
                    project:
                      e.target.value === "global"
                        ? null
                        : (directories[0] ?? ""),
                  })
                }
              >
                <option value="global">{t("globalScope")}</option>
                <option value="project">{t("projectScope")}</option>
              </select>
            </label>
            {draft.project !== null && (
              <>
                <label>
                  {t("projectRoot")}
                  <input
                    list="snippet-folders"
                    required
                    placeholder="/Users/me/Projects/Beluga"
                    value={draft.project}
                    onChange={(e) =>
                      setDraft({ ...draft, project: e.target.value })
                    }
                  />
                </label>
                <datalist id="snippet-folders">
                  {Array.from(new Set(directories)).map((dir) => (
                    <option key={dir} value={dir} />
                  ))}
                </datalist>
                <p>
                  {t("projectHint")}
                </p>
              </>
            )}
            <label className="snippet-enable">
              <input
                type="checkbox"
                checked={draft.enabled}
                onChange={(e) =>
                  setDraft({ ...draft, enabled: e.target.checked })
                }
              />
              {t("enabled")}
            </label>
          </fieldset>
          <div className="snippet-actions">
            <button
              type="button"
              disabled={busy}
              className="button"
              onClick={() => edit()}
            >
              {t("cancel")}
            </button>
            <button className="button accent" disabled={busy}>
              {t("save")}
            </button>
          </div>
        </form>
      ) : (
        <>
          <div className="snippet-tools">
            <label className="snippet-search">
              <svg aria-hidden="true" viewBox="0 0 20 20">
                <circle cx="8.5" cy="8.5" r="5.5" />
                <path d="m13 13 4 4" />
              </svg>
              <input
                type="search"
                aria-label={t("searchSnippets")}
                placeholder={t("searchPlaceholder")}
                value={filter}
                onChange={(e) => setFilter(e.target.value)}
              />
            </label>
            <button
              className="button accent"
              disabled={busy}
              onClick={() => edit(empty())}
            >
              {t("addSnippet")}
            </button>
          </div>
          {!matches.length && (
            <div className="snippet-empty" role="status">
              <svg aria-hidden="true" viewBox="0 0 24 24">
                {query ? (
                  <>
                    <circle cx="10" cy="10" r="7" />
                    <path d="m15.5 15.5 5 5" />
                  </>
                ) : (
                  <path d="M14 2 4 14h7l-1 8 10-12h-7z" />
                )}
              </svg>
              <h2>
                {query
                  ? t("noMatches")
                  : t("noSnippets")}
              </h2>
              {query ? (
                <button className="text-button" onClick={() => setFilter("")}>
                  {t("clearSearch")}
                </button>
              ) : (
                <>
                  <p>
                    {t("snippetHint")}
                  </p>
                  <div className="snippet-example">
                    <kbd>gc</kbd>
                    <span>→</span>
                    <code>{'git commit -m "${0}"'}</code>
                  </div>
                </>
              )}
            </div>
          )}
          {folders.map((folder) => (
            <section key={folder ?? "global"} className="setting-section">
              <h2 title={folder ?? undefined}>
                {folder ?? (t("globalScope"))}
              </h2>
              <div className="setting-group">
                {matches
                  .filter((s) => s.project === folder)
                  .map((s) => (
                    <div key={s.id} className="setting-row">
                      <button
                        title={s.template}
                        className="snippet-copy"
                        disabled={busy}
                        onClick={() => edit(s)}
                      >
                        <strong>
                          <kbd>{s.trigger}</kbd>
                          <span>{s.name}</span>
                        </strong>
                        <code>{s.template}</code>
                      </button>
                      {deleting === s.id ? (
                        <>
                          <button
                            className="text-button"
                            onClick={() => setDeleting("")}
                          >
                            {t("cancel")}
                          </button>
                          <button
                            className="button"
                            disabled={busy}
                            onClick={() =>
                              void run(() =>
                                save(items.filter((row) => row.id !== s.id)),
                              )
                            }
                          >
                            {t("confirmDelete")}
                          </button>
                        </>
                      ) : (
                        <>
                          <button
                            className="button"
                            disabled={busy}
                            onClick={() => edit(s)}
                          >
                            {t("edit")}
                          </button>
                          <button
                            className="button"
                            disabled={busy}
                            onClick={() => setDeleting(s.id)}
                          >
                            {t("delete")}
                          </button>
                          <button
                            className={`switch ${s.enabled ? "is-on" : ""}`}
                            role="switch"
                            aria-checked={s.enabled}
                            aria-label={s.name}
                            disabled={busy}
                            onClick={() =>
                              void run(() =>
                                save(
                                  items.map((row) =>
                                    row.id === s.id
                                      ? { ...row, enabled: !row.enabled }
                                      : row,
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
            </section>
          ))}
          <section
            className="snippet-transfer"
            aria-label={t("transferTitle")}
          >
            <div>
              <h2>{t("transferTitle")}</h2>
              <p>
                {t("importHint")}
              </p>
              <p>
                {t("exportHint")}
              </p>
            </div>
            <div className="snippet-actions">
              <input
                type="file"
                hidden
                accept=".json,application/json"
                ref={file}
                onChange={(e) => {
                  const input = e.target.files?.[0];
                  e.target.value = "";
                  if (input) void run(() => importFile(input));
                }}
              />
              <button
                className="button"
                disabled={busy}
                onClick={() => file.current?.click()}
              >
                {t("importJson")}
              </button>
              <button
                className="button"
                disabled={busy || !items.length}
                onClick={() =>
                  void run(async () => {
                    const path = await invoke<string>("snippets", {
                      action: "export",
                    });
                    setMessage({ key: "exportedTo", values: { path } });
                  })
                }
              >
                {t("exportJson")}
              </button>
            </div>
          </section>
        </>
      )}
    </section>
  );
}
