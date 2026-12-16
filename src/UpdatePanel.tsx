import React, { useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow, LogicalSize } from "@tauri-apps/api/window";
import { ErrorFeedback, useLanguage } from "./i18n";
import { useUpdateText } from "./updateText";
import { useUpdateStatus } from "./updater";
import appIcon from "./assets/app-icon.png";
import "./update.css";

function formatBytes(bytes: number) {
  return bytes >= 1024 * 1024 ? `${(bytes / (1024 * 1024)).toFixed(1)} MB` : `${Math.ceil(bytes / 1024)} KB`;
}

function useCardSize() {
  const card = useRef<HTMLElement>(null);
  useLayoutEffect(() => {
    const element = card.current;
    if (!element) return;
    let lastHeight = 0;
    const observer = new ResizeObserver(() => {
      const height = Math.ceil(element.getBoundingClientRect().height);
      if (!height || height === lastHeight) return;
      lastHeight = height;
      void getCurrentWindow().setSize(new LogicalSize(400, Math.min(480, height)))
        .catch((error) => console.error("Update window size", error));
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  return card;
}

export function UpdatePanel() {
  const { t } = useLanguage();
  const text = useUpdateText();
  const { status, error: connectionError } = useUpdateStatus();
  const card = useCardSize();
  const [error, setError] = useState("");
  const [pending, setPending] = useState(false);
  const acting = useRef(false);
  const phase = status?.phase ?? "idle";
  const failed = phase === "error";
  const downloading = phase === "downloading";
  const checking = phase === "idle" || phase === "checking";
  const ready = phase === "ready";
  const percent = status?.total ? Math.min(100, Math.floor(status.downloaded / status.total * 100)) : undefined;

  async function action(command: string) {
    if (acting.current) return;
    acting.current = true;
    setPending(true);
    setError("");
    try { await invoke(command); }
    catch (cause) { setError(String(cause)); }
    finally { acting.current = false; setPending(false); }
  }

  function close() {
    void invoke("close_update_panel").catch((cause) => setError(String(cause)));
  }
  useEffect(() => {
    const key = (event: KeyboardEvent) => {
      if (event.key === "Escape") close();
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, []);

  const titles = {
    idle: t("checkingUpdates"), checking: t("checkingUpdates"),
    available: text("availableTitle"), downloading: text("downloading"),
    verifying: text("verifying"), ready: text("readyTitle"), installing: text("installing"),
    current: text("currentTitle"), error: text("errorTitle"), unconfigured: text("unconfiguredTitle"),
  };
  const retry = status?.retry ?? "check";
  const retryCommands = { check: "check_app_update", download: "download_app_update", install: "install_app_update" };
  const retryErrors = { check: text("errorCheck"), download: text("errorDownload"), install: text("errorInstall") };
  const primary = failed ? { label: text("retry"), command: retryCommands[retry] }
    : ready ? { label: text("restart"), command: "install_app_update" }
    : phase === "available" ? { label: text("download"), command: "download_app_update" } : null;
  const description = failed ? retryErrors[retry]
    : phase === "unconfigured" ? text("unconfiguredDescription")
    : ready && status?.autoUpdate ? text("onQuit") : null;

  return <main ref={card} className="update-window" aria-labelledby="update-title">
    <header className="update-titlebar" data-tauri-drag-region="deep">{text("title")}</header>
    <div className="update-card">
      <img src={appIcon} width="54" height="54" alt="" draggable={false} />
      <div className="update-copy" role="status">
        <h1 id="update-title">{titles[phase]}</h1>
        {status && <p className="update-versions">{t("version", { version: status.currentVersion })}
          {status.version && <><span aria-hidden="true"> → </span><strong>{status.version}</strong></>}
        </p>}
        {description && <p>{description}</p>}
      </div>
      {phase === "available" && status?.notes?.trim() && <section className="update-notes" aria-label={text("releaseNotes")} tabIndex={0}>{status.notes}</section>}
      {(checking || downloading || phase === "verifying" || phase === "installing") && <div className="update-transfer">
        <progress aria-label={titles[phase]} max={100} value={downloading ? percent : undefined} />
        {downloading && status && <div><span>{formatBytes(status.downloaded)}{status.total ? ` / ${formatBytes(status.total)}` : ""}</span>{percent !== undefined && <span>{percent}%</span>}</div>}
      </div>}
      {failed && status?.error && <details className="update-details"><summary>{t("diagnostics")}</summary><p>{status.error}</p></details>}
      {(error || connectionError) && <ErrorFeedback error={error || connectionError} />}
      <footer className="update-actions">
        {downloading && <button className="button" onClick={() => void invoke("cancel_app_update").catch((cause) => setError(String(cause)))}>{text("cancel")}</button>}
        {primary && <>
          <button className="button" onClick={close}>{text("later")}</button>
          <button className="button accent" disabled={pending || Boolean(connectionError)} onClick={() => void action(primary.command)}>{primary.label}</button>
        </>}
        {(phase === "current" || phase === "unconfigured" || (checking && connectionError)) && <button className="button accent" onClick={close}>{t("done")}</button>}
      </footer>
    </div>
  </main>;
}

export function UpdateSettings() {
  const { t } = useLanguage();
  const text = useUpdateText();
  const { status, error: connectionError } = useUpdateStatus();
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);
  const enabled = Boolean(status?.autoUpdate);
  return <>
    <div className="setting-row"><div className="setting-copy"><h3>{text("title")}</h3>
      {status?.phase === "error" && <p>{text("errorTitle")}</p>}
      {status?.phase === "ready" && <p>{enabled ? text("onQuit") : text("readyTitle")}</p>}
    </div><div className="row-actions"><button className="button" onClick={() => {
      setError(""); void invoke("open_update_panel").catch((cause) => setError(String(cause)));
    }}>{t("checkUpdates")}</button></div></div>
    <div className="setting-row"><div className="setting-copy"><h3>{text("autoUpdate")}</h3><p id="auto-update-description">{text("autoDescription")}</p></div>
      <button className={`switch ${enabled ? "is-on" : ""}`} role="switch" aria-label={text("autoUpdate")} aria-describedby="auto-update-description" aria-checked={enabled} disabled={!status || saving || Boolean(connectionError) || status.phase === "installing"} onClick={() => {
        setSaving(true); setError("");
        void invoke("set_auto_update", { enabled: !enabled }).catch((cause) => setError(String(cause))).finally(() => setSaving(false));
      }}><span /></button>
    </div>
    {(error || connectionError) && <ErrorFeedback error={error || connectionError} />}
  </>;
}
