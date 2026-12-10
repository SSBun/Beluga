import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ErrorFeedback, useLanguage } from "./i18n";
import { useUpdateText } from "./updateText";
import { useUpdateStatus, type UpdatePhase } from "./updater";
import appIcon from "./assets/app-icon.png";
import "./update.css";

function formatBytes(bytes: number) {
  return bytes >= 1024 * 1024 ? `${(bytes / (1024 * 1024)).toFixed(1)} MB` : `${Math.ceil(bytes / 1024)} KB`;
}

export function UpdatePanel() {
  const { t } = useLanguage();
  const text = useUpdateText();
  const { status, error: connectionError } = useUpdateStatus();
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);
  const [pending, setPending] = useState(false);
  const acting = useRef(false);
  const phase: UpdatePhase = status?.phase ?? "idle";
  const previousPhase = useRef(phase);
  const primaryRef = useRef<HTMLButtonElement>(null);
  const secondaryRef = useRef<HTMLButtonElement>(null);
  const descriptionRef = useRef<HTMLParagraphElement>(null);
  const transferring = phase === "downloading" || phase === "verifying";
  const working = phase === "checking" || phase === "installing" || phase === "idle";
  const failed = phase === "error";
  const ready = phase === "ready" || (failed && status?.retry === "install");
  const percent = status?.total ? Math.min(100, Math.floor(status.downloaded / status.total * 100)) : undefined;

  async function action(command: string) {
    if (acting.current) return;
    acting.current = true; setPending(true); setError("");
    try { await invoke(command); }
    catch (cause) { setError(String(cause)); }
    finally { acting.current = false; setPending(false); }
  }

  useEffect(() => {
    // Native close and Escape hide the window; neither cancels a download.
    const key = (event: KeyboardEvent) => {
      if (event.key === "Escape") void invoke("close_update_panel").catch((cause) => setError(String(cause)));
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  }, []);

  useEffect(() => {
    // Keep keyboard focus usable when a button becomes disabled or disappears.
    if (phase !== previousPhase.current) {
      const active = document.activeElement;
      if (active instanceof HTMLButtonElement && (active.disabled || active.hidden)) {
        if (phase === "downloading") secondaryRef.current?.focus();
        else if (phase === "ready" || phase === "error") primaryRef.current?.focus();
        else descriptionRef.current?.focus();
      }
    }
    previousPhase.current = phase;
  }, [phase]);

  let title = t("checkingUpdates");
  let description = text("checkingDescription");
  if (phase === "available") { title = text("availableTitle"); description = text("availableDescription"); }
  else if (phase === "downloading" || phase === "verifying") { title = text("downloadingTitle"); description = text("downloadingDescription"); }
  else if (phase === "ready") { title = text("readyTitle"); description = text("readyDescription", { version: status?.version ?? "" }); }
  else if (phase === "current") { title = text("currentTitle"); description = t("upToDate", { version: status?.currentVersion ?? "" }); }
  else if (phase === "error") {
    title = text("errorTitle");
    description = text(status?.retry === "download" ? "errorDownload" : status?.retry === "install" ? "errorInstall" : "errorCheck");
  } else if (phase === "unconfigured") { title = text("unconfiguredTitle"); description = text("unconfiguredDescription"); }
  else if (phase === "installing") { title = text("installing"); description = text("installingDescription"); }

  const primaryLabel = failed ? text("retry") : phase === "available" ? text("download") : ready ? text("restart") : phase === "current" || phase === "unconfigured" ? t("done") : phase === "verifying" ? text("verifying") : transferring ? text("downloading") : phase === "installing" ? text("installing") : t("checking");
  const primaryCommand = phase === "available" || (failed && status?.retry === "download") ? "download_app_update" : ready ? "install_app_update" : failed ? "check_app_update" : "close_update_panel";
  const showSecondary = phase === "available" || phase === "downloading" || phase === "ready" || failed;
  const hint = ready || phase === "installing" ? text("restartHint") : transferring ? text("downloadingHint") : phase === "available" ? text("downloadHint") : phase === "current" ? text("currentHint") : "";

  return <main className="update-window" aria-labelledby="update-title">
    <header className="update-titlebar" data-tauri-drag-region="deep">{text("title")}</header>
    <div className="update-content">
      <div className="update-hero"><img src={appIcon} alt="" draggable={false} /><div><h1 id="update-title">{title}</h1><p className="update-versions">{status?.currentVersion ? t("version", { version: status.currentVersion }) : t("loading")}{status?.version && <><span aria-hidden="true"> → </span><span>{status.version}</span></>}</p></div></div>
      <p className="update-description" ref={descriptionRef} tabIndex={-1} role="status" aria-live="polite">{description}</p>
      {phase === "available" && <section className="update-release" aria-labelledby="update-release-title"><h2 id="update-release-title">{text("releaseNotes")}</h2><p>{status?.notes?.trim() ? status.notes : text("noNotes")}</p></section>}
      {transferring && <section className="update-transfer" aria-label={text("downloading")}>
        <div className="update-transfer-heading"><span>{text(phase === "verifying" ? "verifying" : "downloading")}</span>{percent !== undefined && <span>{percent}%</span>}</div>
        <progress aria-label={text("downloading")} max={100} value={percent} />
        <p className="update-transfer-bytes">{status?.total ? `${formatBytes(status.downloaded)} / ${formatBytes(status.total)}` : text("downloaded", { downloaded: formatBytes(status?.downloaded ?? 0) })}</p>
      </section>}
      {failed && status?.error && <details className="update-error-details"><summary>{t("diagnostics")}</summary><p>{status.error}</p></details>}
      {!transferring && phase !== "installing" && status && <label className="update-preference"><input type="checkbox" checked={status.autoCheck} disabled={saving || Boolean(connectionError)} onChange={(event) => {
        const enabled = event.target.checked;
        setSaving(true); setError("");
        void invoke("set_update_auto_check", { enabled }).catch((cause) => setError(String(cause))).finally(() => setSaving(false));
      }} />{text("autoCheck")}</label>}
      {(error || connectionError) && <ErrorFeedback error={error || connectionError} />}
    </div>
    <footer className="update-footer">
      {hint && <p className="update-hint">{hint}</p>}
      <div className="update-actions">
        {showSecondary && <button className="button update-button" ref={secondaryRef} disabled={phase === "downloading" ? false : pending} onClick={() => {
          // Cancellation must remain available while the download command is pending.
          if (phase === "downloading") void invoke("cancel_app_update").catch((cause) => setError(String(cause)));
          else void invoke("close_update_panel").catch((cause) => setError(String(cause)));
        }}>{text(phase === "downloading" ? "cancel" : "later")}</button>}
        <button className="button accent update-button" ref={primaryRef} disabled={pending || working || transferring || Boolean(connectionError)} onClick={() => void action(primaryCommand)}>{primaryLabel}</button>
      </div>
    </footer>
  </main>;
}

export function UpdateSettings() {
  const { t } = useLanguage();
  const text = useUpdateText();
  const { status, error: connectionError } = useUpdateStatus();
  const [error, setError] = useState("");
  const [saving, setSaving] = useState(false);
  return <>
    <div className="setting-row"><div className="setting-copy"><h3>{text("title")}</h3></div><div className="row-actions"><button className="button" onClick={() => {
      setError(""); void invoke("open_update_panel").catch((cause) => setError(String(cause)));
    }}>{t("checkUpdates")}</button></div></div>
    <div className="setting-row"><div className="setting-copy"><h3>{text("autoCheck")}</h3></div><div className="row-actions"><button className={`switch ${status?.autoCheck ? "is-on" : ""}`} role="switch" aria-label={text("autoCheck")} aria-checked={Boolean(status?.autoCheck)} disabled={!status || saving || Boolean(connectionError)} onClick={() => {
      setSaving(true); setError("");
      void invoke("set_update_auto_check", { enabled: !status?.autoCheck }).catch((cause) => setError(String(cause))).finally(() => setSaving(false));
    }}><span /></button></div></div>
    {(error || connectionError) && <ErrorFeedback error={error || connectionError} />}
  </>;
}
