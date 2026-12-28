import React, { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ErrorFeedback, languages, useLanguage, type Language, type Message, type MessageKey } from "./i18n";
import { UpdateSettings } from "./UpdatePanel";
import { SchemeSettings } from "./SchemeSettings";
import { SyncSettings } from "./SyncSettings";
import { UsageStats } from "./UsageStats";
import { ShortcutSettings } from "./ShortcutSettings";
import { HistorySettings } from "./HistorySettings";
import { ExtensionSettings } from "./ExtensionSettings";
import { SnippetSettings } from "./SnippetSettings";
import { GitHubStarLink } from "./GitHubStarLink";
import appIcon from "./assets/app-icon.png";

type TerminalId = "terminal" | "iterm2" | "ghostty" | "kaku" | "rex";
type Page = "sync" | "shortcuts" | "general" | "usage" | "history" | "snippets" | "extensions" | "terminals" | "ssh" | "permissions" | "developer" | "about";
type Terminal = { id: TerminalId; name: string; program: string; appInstalled: boolean; appPath?: string; integrated: boolean; error?: string };
type Status = {
  version: string; enabled: boolean; documentation: boolean; acceptKey: "enter" | "tab"; ssh: boolean; terminalAvailable: boolean; accessibility: boolean; candidateReady: boolean;
  shellMode: "pty" | "auto" | "zle";
  sessions: { id: string; cwd: string; running: boolean; terminal?: string }[];
};
const pages: { id: Page; name: MessageKey; icon: string; color: string }[] = [
  { id: "general", name: "general", icon: "M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8m-2-5h4l1 3 3 1 3-1 2 4-2 2v3l2 2-2 4-3-1-3 1-1 3h-4l-1-3-3-1-3 1-2-4 2-2v-3l-2-2 2-4 3 1 3-1z", color: "gray" },
  { id: "history", name: "smartHistory", icon: "M3 4v6h6M3.5 10a9 9 0 1 1 2 8M12 7v5l3 2", color: "orange" },
  { id: "shortcuts", name: "shortcuts", icon: "M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2M6 9h.5M10 9h.5M14 9h.5M18 9h.5M6 12h.5M10 12h.5M14 12h.5M18 12h.5M8 15h8", color: "indigo" },
  { id: "snippets", name: "snippets", icon: "M14 2 4 14h7l-1 8 10-12h-7z", color: "blue" },
  { id: "extensions", name: "extTitle", icon: "M4 4h6a3 3 0 1 1 6 0h4v6a3 3 0 1 0 0 6v4H4v-5a3 3 0 1 0 0-6z", color: "ext-icon" },
  { id: "terminals", name: "terminals", icon: "m5 7 5 5-5 5m8 0h6", color: "green" },
  { id: "ssh", name: "sshTitle", icon: "M21 12a9 9 0 1 1-18 0 9 9 0 0 1 18 0M3 12h18M12 3q-8 9 0 18 8-9 0-18Z", color: "indigo" },
  { id: "permissions", name: "permissions", icon: "M12 3 4 6v6c0 5 8 9 8 9s8-4 8-9V6zm-4 9 3 3 5-6", color: "blue" },
  { id: "developer", name: "developer", icon: "m7 7-5 5 5 5m10-10 5 5-5 5M14 4l-4 16", color: "indigo" },
  { id: "sync", name: "deviceSync", icon: "M20 11a8 8 0 0 0-14-4L3 10m0-6v6h6m-5 3a8 8 0 0 0 14 4l3-3m0 6v-6h-6", color: "blue" },
  { id: "usage", name: "usageTitle", icon: "M5 20v-6m7 6V4m7 16V9", color: "usage-icon" },
  { id: "about", name: "about", icon: "M12 11v6m0-10v1m9 4a9 9 0 1 1-18 0 9 9 0 0 1 18 0", color: "purple" },
];
function Row({ title, description, children }: { title: string; description?: string; children?: React.ReactNode }) {
  return <div className="setting-row"><div className="setting-copy"><h3>{title}</h3>{description && <p>{description}</p>}</div><div className="row-actions">{children}</div></div>;
}
function Group({ title, children, selectable }: { title: string; children: React.ReactNode; selectable?: boolean }) {
  return <section className="setting-section" aria-label={title}><h2>{title}</h2><div className={selectable ? "setting-group session-row" : "setting-group"}>{children}</div></section>;
}
export function App() {
  const { language, ready: languageReady, saving: languageSaving, error: languageError, changeLanguage, t } = useLanguage();
  const [status, setStatus] = useState<Status>();
  const [terminals, setTerminals] = useState<Terminal[]>([]);
  const [cliInstalled, setCliInstalled] = useState<boolean>();
  const terminalRevision = useRef(0);
  const cliRevision = useRef(0);
  const refreshTerminals = useCallback(async () => {
    const current = ++terminalRevision.current;
    const next = await invoke<Terminal[]>("terminal_status");
    if (current === terminalRevision.current) setTerminals(next);
  }, []);
  const refreshTerminalSettings = useCallback(async () => {
    const current = ++cliRevision.current;
    const refreshCli = invoke<boolean>("cli_install_status").then((installed) => {
      if (current === cliRevision.current) setCliInstalled(installed === true);
    }).catch((cause) => {
      if (current !== cliRevision.current) return;
      setCliInstalled(false);
      throw cause;
    });
    await Promise.all([refreshTerminals(), refreshCli]);
  }, [refreshTerminals]);
  const [page, setPage] = useState<Page>("general");
  const [historyDraft, setHistoryDraft] = useState<{ command: string }>();
  useEffect(() => {
    const subscription = listen<string>("history-snippet-draft", ({ payload }) => {
      setHistoryDraft({ command: payload });
      setPage("snippets");
    });
    return () => { void subscription.then((off) => off()).catch(() => {}); };
  }, []);
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState<Message | null>(null);
  const [noticePage, setNoticePage] = useState<Page>("general");
  const revision = useRef(0);
  const refresh = useCallback(async () => {
    const current = ++revision.current;
    const next = await invoke<Status>("app_status");
    if (current === revision.current) setStatus(next);
  }, []);
  useEffect(() => {
    let active = true;
    const update = () => { if (active) void refresh().catch((e) => { if (active) setError(String(e)); }); };
    const subscriptions = ["sessions-changed", "control-state-changed"].map((event) => listen(event, update));
    update(); window.addEventListener("focus", update);
    const visible = () => { if (!document.hidden) update(); };
    document.addEventListener("visibilitychange", visible);
    const timer = setInterval(update, 1500);
    return () => {
      active = false; window.removeEventListener("focus", update); document.removeEventListener("visibilitychange", visible); clearInterval(timer);
      for (const subscription of subscriptions) void subscription.then((off) => off()).catch(() => {});
    };
  }, [refresh]);
  useEffect(() => {
    if (page !== "terminals" && page !== "developer") return;
    let active = true;
    const load = page === "developer" ? refreshTerminals : refreshTerminalSettings;
    const update = () => { if (active) void load().catch((e) => { if (active) setError(String(e)); }); };
    const subscription = listen("control-state-changed", update);
    update();
    window.addEventListener("focus", update);
    const visible = () => { if (!document.hidden) update(); };
    document.addEventListener("visibilitychange", visible);
    return () => {
      active = false; ++terminalRevision.current; ++cliRevision.current;
      window.removeEventListener("focus", update);
      document.removeEventListener("visibilitychange", visible);
      void subscription.then((off) => off()).catch(() => {});
    };
  }, [page, refreshTerminals, refreshTerminalSettings]);
  async function action(name: string, operation: () => Promise<unknown>, message?: Message) {
    if (busy) return;
    setBusy(name); setError(""); setNotice(null); setNoticePage(page);
    try { await operation(); if (message) setNotice(message); await refresh(); }
    catch (e) { setError(String(e)); }
    finally { setBusy(null); }
  }
  const permissions = () => action("permissions", () => invoke("open_accessibility_settings"), { key: "permissionsOpened" });
  const reveal = () => action("reveal", () => invoke("reveal_current_application"), { key: "appRevealed" });
  const toggle = () => status && action("toggle", () => invoke("set_completion_enabled", { enabled: !status.enabled }));
  const configure = (terminal: Terminal) => action(`configure:${terminal.id}`, () => invoke("configure_terminal", { terminal: terminal.id, enabled: !terminal.integrated }).then(() => refreshTerminals()), { key: terminal.integrated ? "supportRemoved" : "supportInstalled", values: { terminal: terminal.name } });
  const open = (terminal: Terminal) => action(`open:${terminal.id}`, () => invoke("open_terminal", { terminal: terminal.id }), { key: "terminalOpened", values: { terminal: terminal.name } });
  const installCli = () => action("install-cli", async () => {
    await invoke("install_cli");
    ++cliRevision.current;
    setCliInstalled(true);
  }, { key: "cliInstalled" });
  const cliLabel = busy === "install-cli" ? "installingCli" : cliInstalled === undefined ? "checking" : cliInstalled ? "cliInstalledLabel" : "installCli";
  const phase = t(!status ? "readingStatus" : status.enabled ? "enabled" : "paused");
  const permissionRow = <Row title={t("accessibility")} description={t(status?.accessibility ? "accessibilityGrantedDescription" : "accessibilityDescription")}>
    <span className={`status-label ${status?.accessibility ? "positive" : ""}`}>{t(status?.accessibility ? "granted" : "notGranted")}</span>
    <button className="button" data-action="permissions" disabled={busy !== null} onClick={() => void permissions()}>{t(busy === "permissions" ? "opening" : status?.accessibility ? "permissionSettings" : "setPermissions")}</button>
  </Row>;
  return <div className="settings-shell">
    <aside className="sidebar">
      <div className="sidebar-titlebar" data-tauri-drag-region aria-hidden="true" />
      <div className="sidebar-brand" data-tauri-drag-region="deep"><img className="brand-mark" src={appIcon} alt="" draggable={false} /><div>Beluga<small>{t("tagline")}</small></div></div>
      <nav aria-label={t("categories")}>{pages.map((item) => <button key={item.id} data-page={item.id} aria-current={page === item.id ? "page" : undefined} onClick={() => {
        if (item.id === "terminals" && page !== "terminals") setCliInstalled(undefined);
        setPage(item.id);
      }} className={`navigation-item ${page === item.id ? "selected" : ""}`}>
        <span className={`navigation-icon ${item.color}`}><svg viewBox="0 0 24 24" aria-hidden="true"><path d={item.icon} /></svg></span>{t(item.name)}
      </button>)}</nav>
      <div className="sidebar-status"><span className={`dot ${status?.enabled ? "ready" : ""}`} /><span>{phase}</span><small>{status?.version ? t("version", { version: status.version }) : t("connecting")}</small></div>
    </aside>
    <main className="settings-main">
      <header className="page-header" data-tauri-drag-region="deep"><h1>{t(pages.find((item) => item.id === page)!.name)}</h1></header>
      <div className="settings-content" id="settings-content" key={page}>
        {page === "general" && <>
          <div className="application-summary"><img className="brand-mark large" src={appIcon} alt="" draggable={false} /><div><h2>Beluga</h2><p>{t("summary")}</p></div><span className="phase">{phase}</span></div>
          <Group title={t("language")}><Row title={t("language")} description={t("languageDescription")}><select className="language-select" aria-label={t("language")} value={language} disabled={!languageReady || languageSaving} onChange={(event) => void changeLanguage(event.target.value as Language)}>{languages.map(({ code, name }) => <option key={code} value={code} lang={code}>{name}</option>)}</select></Row></Group>
          <Group title={t("completion")}><Row title={t("autocomplete")} description={t("completionDescription")}><button className={`switch ${status?.enabled ? "is-on" : ""}`} role="switch" aria-label={t("autocomplete")} aria-checked={Boolean(status?.enabled)} disabled={!status || busy !== null} onClick={() => void toggle()}><span /></button></Row>
            <Row title={t("docPreview")} description={t("docPreviewHint")}>
              <button className={`switch ${status?.documentation ? "is-on" : ""}`}
                role="switch" aria-label={t("docPreview")} aria-checked={Boolean(status?.documentation)}
                disabled={!status || busy !== null}
                onClick={() => void action("documentation", () => invoke("set_documentation_preview", { enabled: !status?.documentation }))}>
                <span />
              </button>
            </Row>
            <Row title={t("acceptCompletion")} description={t("acceptCompletionDescription")}>
              {(["enter", "tab"] as const).map((key) => <button
                key={key} type="button" data-accept-key={key}
                className={`button ${(status?.acceptKey === "tab" ? "tab" : "enter") === key ? "accent" : ""}`}
                aria-pressed={(status?.acceptKey === "tab" ? "tab" : "enter") === key}
                disabled={!status || busy !== null}
                onClick={() => void action(`accept-key:${key}`, () => invoke("set_completion_accept_key", { key }))}>
                {t(key === "enter" ? "acceptCompletionEnter" : "acceptCompletionTab")}
              </button>)}
            </Row>
            <Row title={t("engine")}><span className="status-label"><span className={`dot ${status?.candidateReady ? "ready" : ""}`} />{t(status?.candidateReady ? "ready" : "loading")}</span></Row>
          </Group>
          <section className="setting-section scheme-section" aria-labelledby="scheme-title">
            <h2 id="scheme-title">{t("scheme")}</h2>
            <SchemeSettings />
          </section>
        </>}
        {page === "sync" && <SyncSettings />}
        {page === "usage" && <UsageStats />}
        {page === "shortcuts" && <ShortcutSettings />}
        {page === "history" && <HistorySettings />}
        {page === "snippets" && <SnippetSettings historyDraft={historyDraft} consumeDraft={() => setHistoryDraft(undefined)} directories={status?.sessions.map(s => s.cwd).filter(Boolean) ?? []} />}
        {page === "extensions" && <ExtensionSettings directories={status?.sessions.map(s => s.cwd).filter(Boolean) ?? []} />}
        {page === "ssh" && <>
          <p className="page-description">{t("sshIntro")}</p>
          <Group title={t("completion")}>
            <Row title={t("sshPanel")} description={t("sshHint")}>
              <button className={`switch ${status?.ssh ? "is-on" : ""}`} role="switch"
                aria-label={t("sshPanel")} aria-checked={Boolean(status?.ssh)} disabled={!status || busy !== null}
                onClick={() => void action("ssh", () => invoke("set_ssh_panel", { enabled: !status?.ssh }))}>
                <span />
              </button>
            </Row>
            {status && !status.enabled && <Row title={t("sshGlobalOff")} />}
          </Group>
          <Group title={t("sshConnect")} selectable>
            <Row title="beluga ssh user@host" description={t("sshRequirements")} />
            <Row title="beluga ssh --extension mycli user@host" description={t("sshShare")} />
          </Group>
        </>}
        {page === "terminals" && <>
          <p className="page-description">{t("terminalsDescription")}</p>
          <Group title={t("shellMode")}>
            <Row title={t("shellMode")} description={t("shellModeHint")}>
              <select className="language-select" aria-label={t("shellMode")} value={status?.shellMode ?? "zle"}
                disabled={!status || busy !== null} onChange={(event) => {
                  const mode = event.currentTarget.value;
                  void action("shellMode", () => invoke("set_shell_mode", { mode }));
                }}>
                <option value="pty">PTY</option>
                <option value="zle">ZLE</option>
                <option value="auto">{t("shellModeAuto")}</option>
              </select>
            </Row>
          </Group>
          <Group title={t("supportedTerminals")}>{terminals.map((terminal) => {
            const program = terminal.program;
            const count = status?.sessions.filter((s) => s.terminal === program).length ?? 0;
            return <div className="terminal-row" key={terminal.id} data-terminal={terminal.id}>
              {terminal.appPath ? <img className="terminal-icon" alt="" src={`beluga://icon${terminal.appPath.split("/").map(encodeURIComponent).join("/")}`} /> : <span className="terminal-icon placeholder" aria-hidden="true">›_</span>}
              <div className="setting-copy"><h3>{terminal.name}</h3><p>{t(!terminal.appInstalled ? "terminalMissing" : terminal.integrated ? "terminalIntegrated" : "terminalDetected")}</p>{count > 0 && <span className="connected-label">{t("connectedSessions", { count })}</span>}{terminal.error && <div className="inline-error">{t("terminalReadFailed")}<details><summary>{t("diagnostics")}</summary>{terminal.error}</details></div>}</div>
              <div className="row-actions"><button className="button" data-action="open-terminal" disabled={!terminal.appInstalled || busy !== null} onClick={() => void open(terminal)}>{t("open")}</button><button className={`button ${terminal.integrated ? "" : "accent"}`} data-action="configure-terminal" disabled={busy !== null || !terminal.appInstalled || !status?.terminalAvailable} onClick={() => void configure(terminal)}>{t(busy === `configure:${terminal.id}` ? "processing" : terminal.integrated ? "removeSupport" : "installSupport")}</button></div>
            </div>;
          })}{!terminals.length && <Row title={t("detectingTerminals")} description={t("detectingDescription")} />}</Group>
          <p className="section-note">{t("terminalNote")}</p>
          <Group title={t("commandLine")}><Row title={t("commandLine")} description={t("commandLineDescription")}>
            <button className="button" data-action="install-cli" disabled={busy !== null || !status?.terminalAvailable || cliInstalled !== false} onClick={() => void installCli()}>{t(cliLabel)}</button>
          </Row></Group>
          <button className="text-button" disabled={busy !== null} onClick={() => void action("refresh-terminals", refreshTerminalSettings)}>{t("detectAgain")}</button>
        </>}
        {page === "developer" && <Group title={status ? t("connectedSessions", { count: status.sessions.length }) : t("loading")}>
          {status?.sessions.slice().sort((a, b) => a.id.localeCompare(b.id)).map((session) => {
            const name = terminals.find(({ program }) => program === session.terminal)?.name || session.terminal || "zsh";
            return <div className="setting-row session-row" key={session.id}>
              <div className="setting-copy">
                <h3>{name} <code title={session.id}>{session.id.slice(0, 8)}</code></h3>
                <p>{session.cwd}</p>
              </div>
              <span className="status-label"><span className={`dot ${session.running ? "" : "ready"}`} />{t(session.running ? "processing" : "ready")}</span>
            </div>;
          })}
          {status?.sessions.length === 0 && <Row title={t("noSessions")} />}
        </Group>}
        {page === "permissions" && <><p className="page-description">{t("permissionsDescription")}</p><Group title={t("systemPermissions")}>{permissionRow}<Row title={t("checkPermissions")} description={t("checkPermissionsDescription")}><button className="button" disabled={busy !== null} onClick={() => void action("check-permissions", refresh, { key: "permissionsChecked" })}>{t(busy === "check-permissions" ? "checking" : "checkAgain")}</button></Row></Group><Group title={t("permissionRecovery")}><Row title={t("showApp")} description={t("showAppDescription")}><button className="button" data-action="reveal-app" disabled={busy !== null} onClick={() => void reveal()}>{t("showFinder")}</button></Row></Group><p className="section-note">{t("permissionNote")}</p></>}
        {page === "about" && <><div className="about-heading"><img className="brand-mark large" src={appIcon} alt="" draggable={false} /><h2>Beluga</h2><p>{t("tagline")}</p><span className="status-label">{t("version", { version: status?.version ?? "—" })}</span><GitHubStarLink /></div><Group title={t("appInformation")}><UpdateSettings /><Row title={t("appLocation")}><button className="button" onClick={() => void reveal()}>{t("showFinder")}</button></Row></Group></>}
        {notice && noticePage === page && <p className="feedback" role="status">{t(notice.key, notice.values)}</p>}
        {languageError && <p className="feedback error" role="alert">{t(languageError)}</p>}
        {error && <ErrorFeedback error={error} />}
      </div>
    </main>
  </div>;
}
