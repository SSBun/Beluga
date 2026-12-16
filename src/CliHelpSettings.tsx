import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useLanguage, type MessageKey } from "./i18n";
import "./cli-help.css";

type Entries = Record<string, BelugaHelpNode & { path: string }>;

function HelpTree({ node, tokens, busy, read }: {
  node: BelugaHelpNode;
  tokens: string[];
  busy: boolean;
  read: (path: string[]) => void;
}) {
  const { t } = useLanguage();
  if (!node.flags.length && !node.commands.length) return null;
  return <details>
    <summary>{t("cliHelpCount", { count: node.flags.length, commands: node.commands.length })}</summary>
    {node.flags.map((flag) => <p key={flag.name[0]}><code>{flag.name.join(", ")}</code> {flag.description}</p>)}
    {node.commands.map((child) => {
      const path = [...tokens, child.name];
      return <div className="cli-help-child" key={child.name}>
        <div className="cli-help-actions">
          <div><strong>{child.name}</strong><code>{path.join(" ")} --help</code></div>
          <button className="button" disabled={busy} onClick={() => read(path)}>
            {t(child.flags.length || child.commands.length ? "cliHelpRefresh" : "cliHelpRead")}
          </button>
        </div>
        {child.description && <p>{child.description}</p>}
        <HelpTree node={child} tokens={path} busy={busy} read={read} />
      </div>;
    })}
  </details>;
}
const errors: MessageKey[] = ["cliHelpPath", "cliHelpStorage", "cliHelpFailed", "cliHelpConflict", "cliHelpEmpty"];

export function CliHelpSettings() {
  const { t } = useLanguage();
  const [entries, setEntries] = useState<Entries>({});
  const [path, setPath] = useState("");
  const [busy, setBusy] = useState(true);
  const [error, setError] = useState<MessageKey>();
  const revision = useRef(0);
  async function run(action: "list" | "read" | "remove", file?: string, subcommands?: string[]) {
    const id = ++revision.current;
    setBusy(true);
    setError(undefined);
    try {
      const next = await invoke<Entries>("cli_help", { action, path: file, subcommands });
      if (id !== revision.current) return;
      setEntries(next);
      if (action === "read" && !subcommands && file === path.trim()) setPath("");
    } catch (reason) {
      if (id === revision.current) setError(errors.find((key) => key === reason) ?? "cliHelpFailed");
    } finally {
      if (id === revision.current) setBusy(false);
    }
  }
  useEffect(() => {
    void run("list");
    return () => { ++revision.current; };
  }, []);
  return <section className="setting-section cli-help" aria-labelledby="cli-help-title">
    <h2 id="cli-help-title">{t("cliHelpTitle")}</h2>
    <div className="setting-group" aria-busy={busy}>
      <p id="cli-help-hint">{t("cliHelpHint")}</p>
      <div className="cli-help-actions">
        <input aria-label={t("cliHelpTitle")} aria-describedby="cli-help-hint" placeholder="/opt/homebrew/bin/mycli"
          autoComplete="off" spellCheck={false} disabled={busy} value={path} onChange={(event) => setPath(event.target.value)} />
        <button className="button accent" disabled={busy || !path.trim()} onClick={() => void run("read", path.trim())}>{t("cliHelpRead")}</button>
      </div>
      {busy && <p role="status">{t("loading")}</p>}
      {error && <p role="alert">{t(error)}</p>}
      {Object.entries(entries).map(([name, entry]) => <div className="cli-help-entry" key={name}>
        <div className="cli-help-actions">
          <div><strong>{name}</strong><code>{entry.path}</code></div>
          <button className="button" disabled={busy} onClick={() => void run("read", entry.path)}>{t("cliHelpRefresh")}</button>
          <button className="button" disabled={busy} onClick={() => void run("remove", entry.path)}>{t("delete")}</button>
        </div>
        <HelpTree node={entry} tokens={[]} busy={busy} read={(tokens) => void run("read", entry.path, tokens)} />
      </div>)}
    </div>
  </section>;
}
