import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ErrorFeedback, useLanguage } from "./i18n";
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

export function SnippetSettings({ directories }: { directories: string[] }) {
  const { t, language } = useLanguage();
  const zh = language === "zh-CN";
  const [items, setItems] = useState<Snippet[]>();
  const [draft, setDraft] = useState<Snippet>();
  const [filter, setFilter] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [message, setMessage] = useState<string>();
  const [deleting, setDeleting] = useState("");
  const file = useRef<HTMLInputElement>(null);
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
    if (input.size > 16 * 1024 * 1024)
      return setError(zh ? "文件不能超过 16 MB" : "File exceeds 16 MB.");
    const contents = await input.text();
    let data: unknown;
    try {
      data = JSON.parse(contents);
    } catch {
      return setError(
        zh
          ? "请选择 JSON 片段数组"
          : "Expected a JSON array of up to 1,000 snippets.",
      );
    }
    if (!Array.isArray(data) || data.length > 1000)
      return setError(
        zh
          ? "请选择 JSON 片段数组"
          : "Expected a JSON array of up to 1,000 snippets.",
      );
    // Imported records never overwrite an existing ID or execute during import.
    const additions = data.map((row) => ({ ...row, id: crypto.randomUUID() }));
    await save([...(items ?? []), ...additions]);
    setFilter("");
    setMessage(
      zh ? `已导入 ${data.length} 条片段` : `Imported ${data.length} snippets.`,
    );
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
      {error && <ErrorFeedback error={error} />}
      {message && (
        <p className="feedback" role="status">
          {message}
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
              ? zh
                ? "编辑片段"
                : "Edit snippet"
              : zh
                ? "新建片段"
                : "New snippet"}
          </h2>
          <fieldset className="setting-group" disabled={busy}>
            <label>
              {zh ? "名称" : "Name"}
              <input
                autoFocus
                required
                maxLength={128}
                value={draft.name}
                placeholder={zh ? "提交 Git 更改" : "Git commit"}
                onChange={(e) => setDraft({ ...draft, name: e.target.value })}
              />
            </label>
            <label>
              {zh ? "触发词" : "Trigger"}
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
            <TemplateEditor
              value={draft.template}
              onChange={(template) => setDraft({ ...draft, template })}
            />
            <p>{t("templateHint")}</p>
            <label>
              {zh ? "作用域" : "Scope"}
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
                <option value="global">{zh ? "全局" : "Global"}</option>
                <option value="project">{zh ? "项目" : "Project"}</option>
              </select>
            </label>
            {draft.project !== null && (
              <>
                <label>
                  {zh ? "项目根目录" : "Project root"}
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
                  {zh
                    ? "在该目录及子目录内优先使用此片段。"
                    : "Takes priority in this folder and its subfolders."}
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
              {zh ? "取消" : "Cancel"}
            </button>
            <button className="button accent" disabled={busy}>
              {zh ? "保存" : "Save"}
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
                aria-label={zh ? "搜索片段" : "Search snippets"}
                placeholder={zh ? "搜索片段…" : "Search snippets\u2026"}
                value={filter}
                onChange={(e) => setFilter(e.target.value)}
              />
            </label>
            <button
              className="button accent"
              disabled={busy}
              onClick={() => edit(empty())}
            >
              {zh ? "＋ 新建片段" : "\uff0b New snippet"}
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
                  ? zh
                    ? "没有匹配的片段"
                    : "No matching snippets"
                  : zh
                    ? "还没有命令片段"
                    : "No snippets yet"}
              </h2>
              {query ? (
                <button className="text-button" onClick={() => setFilter("")}>
                  {zh ? "清除搜索" : "Clear search"}
                </button>
              ) : (
                <>
                  <p>
                    {zh
                      ? "将常用命令保存为片段，在终端输入触发词即可补全。"
                      : "Save a command, then type its trigger in the terminal to complete it."}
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
                {folder ?? (zh ? "全局" : "Global")}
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
                            {zh ? "取消" : "Cancel"}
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
                            {zh ? "确认删除" : "Confirm delete"}
                          </button>
                        </>
                      ) : (
                        <>
                          <button
                            className="button"
                            disabled={busy}
                            onClick={() => edit(s)}
                          >
                            {zh ? "编辑" : "Edit"}
                          </button>
                          <button
                            className="button"
                            disabled={busy}
                            onClick={() => setDeleting(s.id)}
                          >
                            {zh ? "删除" : "Delete"}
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
            aria-label={zh ? "导入与导出" : "Import and export"}
          >
            <div>
              <h2>{zh ? "导入与导出" : "Import and export"}</h2>
              <p>
                {zh
                  ? "导入会追加片段，触发词冲突时整批取消。"
                  : "Imports append snippets. Conflicting triggers cancel the entire import."}
              </p>
              <p>
                {zh
                  ? "导出文件保存在下载目录，包含所有命令和项目路径。"
                  : "Exports include all commands and project paths and are saved in Downloads."}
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
                {zh ? "导入 JSON" : "Import JSON"}
              </button>
              <button
                className="button"
                disabled={busy || !items.length}
                onClick={() =>
                  void run(async () => {
                    const path = await invoke<string>("snippets", {
                      action: "export",
                    });
                    setMessage((zh ? "已导出至 " : "Exported to ") + path);
                  })
                }
              >
                {zh ? "导出 JSON" : "Export JSON"}
              </button>
            </div>
          </section>
        </>
      )}
    </section>
  );
}
