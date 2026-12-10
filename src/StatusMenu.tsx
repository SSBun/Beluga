import React, { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useLanguage } from "./i18n";
import appIcon from "./assets/app-icon.png";

type Status = { enabled: boolean; version: string; accessibility: boolean };

export function StatusMenu() {
  const { t } = useLanguage();
  const [status, setStatus] = useState<Status>();
  const [busy, setBusy] = useState(false);
  const [checking, setChecking] = useState(false);
  const [error, setError] = useState("");
  const revision = useRef(0);
  const refresh = useCallback(async () => {
    const current = ++revision.current;
    const next = await invoke<Status>("app_status");
    if (current === revision.current) setStatus(next);
  }, []);

  useEffect(() => {
    let active = true;
    const read = () => { if (active) void refresh().catch((e) => { if (active) setError(String(e)); }); };
    const subscriptions = [listen("control-state-changed", read), listen("status-menu-opened", read)];
    const key = (event: KeyboardEvent) => { if (event.key === "Escape") void invoke("status_menu_action", { action: "hide" }).catch(() => {}); };
    read();
    window.addEventListener("focus", read);
    window.addEventListener("keydown", key);
    return () => {
      active = false; ++revision.current;
      window.removeEventListener("focus", read);
      window.removeEventListener("keydown", key);
      for (const subscription of subscriptions) void subscription.then((off) => off()).catch(() => {});
    };
  }, [refresh]);

  async function toggle() {
    if (!status || busy) return;
    setBusy(true); setError("");
    try {
      const enabled = await invoke<boolean>("set_completion_enabled", { enabled: !status.enabled });
      setStatus((current) => current && { ...current, enabled });
      await refresh();
    } catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  }

  async function checkUpdate() {
    if (checking) return;
    setChecking(true); setError("");
    try {
      await invoke("open_update_panel");
    } catch (e) { setError(String(e)); }
    finally { setChecking(false); }
  }

  async function action(action: "settings" | "quit") {
    if (busy) return;
    setBusy(true); setError("");
    try { await invoke("status_menu_action", { action }); }
    catch (e) { setError(String(e)); }
    finally { setBusy(false); }
  }

  const statusMessage = t(!status ? "readingStatus" : status.enabled ? "completionOn" : "completionOff");
  const updateMessage = error ? `${t("operationFailed")}: ${error}` : checking ? t("checkingUpdates") : "";
  const updateBadge = checking ? "…" : error ? "!" : "";

  return <main className="status-popover" aria-label={t("statusMenu")}>
    <header className="status-popover-header">
      <img src={appIcon} alt="" draggable={false} />
      <div><h1>Beluga</h1><p role="status" title={statusMessage}><span className={`dot ${status?.enabled ? "ready" : ""}`} /><span className="status-popover-status-text">{statusMessage}</span></p></div>
      <button className={`switch ${status?.enabled ? "is-on" : ""}`} role="switch" aria-label={t("autocomplete")} aria-checked={Boolean(status?.enabled)} disabled={!status || busy} onClick={() => void toggle()}><span /></button>
    </header>
    <div className="status-popover-permission" role="group" aria-label={t("systemPermissions")}>
      <span className="status-popover-permission-label" title={t("accessibility")}>{t("accessibility")}</span>
      <span className={`status-popover-permission-state ${!status ? "" : status.accessibility ? "is-granted" : "is-missing"}`} role="status">{t(!status ? "checking" : status.accessibility ? "granted" : "notGranted")}</span>
    </div>
    <div className="status-popover-separator" />
    <nav aria-label={t("appActions")}>
      <button className="status-popover-item status-popover-update" title={updateMessage || t("checkUpdates")} aria-describedby={updateMessage ? "status-update-message" : undefined} disabled={checking} onClick={() => void checkUpdate()}>
        <span className="status-popover-update-label">{t("checkUpdates")}</span>
        {updateBadge && <span className={`status-popover-update-info ${error ? "is-error" : ""}`}>{updateBadge}</span>}
      </button>
      <button className="status-popover-item" disabled={busy} onClick={() => void action("settings")}>{t("settings")}</button>
      <div className="status-popover-separator" />
      <button className="status-popover-item" disabled={busy} onClick={() => void action("quit")}>{t("quit")}</button>
    </nav>
    <span id="status-update-message" className="status-popover-announcement" role={error ? "alert" : "status"}>{updateMessage}</span>
  </main>;
}
