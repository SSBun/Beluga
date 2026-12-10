import React, { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useLanguage, type MessageKey } from "./i18n";
import whaleMark from "./assets/whale-mark.png";

type GuideInfo = { granted: boolean; appPath?: string | null; error?: string | null };

export function PermissionGuide() {
  const { t } = useLanguage();
  const [info, setInfo] = useState<GuideInfo>();
  const [error, setError] = useState<MessageKey | null>(null);
  const [readError, setReadError] = useState<MessageKey | null>(null);
  const [busy, setBusy] = useState(false);
  const [dragging, setDragging] = useState(false);
  const origin = useRef<{ x: number; y: number; pointer: number }>();
  const mounted = useRef(true);
  const revision = useRef(0);
  const refresh = useCallback(async () => {
    const current = ++revision.current;
    const next = await invoke<GuideInfo>("permission_guide_info");
    if (mounted.current && current === revision.current) { setInfo(next); setReadError(null); }
  }, []);
  useEffect(() => {
    mounted.current = true;
    const update = () => { void refresh().catch(() => { if (mounted.current) setReadError("permissionReadFailed"); }); };
    update();
    const timer = setInterval(update, 1000);
    window.addEventListener("focus", update);
    return () => { mounted.current = false; clearInterval(timer); window.removeEventListener("focus", update); };
  }, [refresh]);

  function pointerDown(event: React.PointerEvent<HTMLDivElement>) {
    if (event.button !== 0 || !info?.appPath || dragging) return;
    event.preventDefault(); setError(null);
    origin.current = { x: event.clientX, y: event.clientY, pointer: event.pointerId };
    event.currentTarget.setPointerCapture(event.pointerId);
  }
  async function pointerMove(event: React.PointerEvent<HTMLDivElement>) {
    const start = origin.current;
    if (!start || !(event.buttons & 1) || Math.hypot(event.clientX - start.x, event.clientY - start.y) < 5) return;
    origin.current = undefined;
    if (event.currentTarget.hasPointerCapture(start.pointer)) event.currentTarget.releasePointerCapture(start.pointer);
    setDragging(true);
    try { await invoke("drag_current_application"); }
    catch (e) { console.error(e); if (mounted.current) setError("dragFailed"); }
    finally { if (mounted.current) { setDragging(false); void refresh().catch(() => setReadError("permissionReadFailed")); } }
  }
  async function action(command: string) {
    if (busy) return;
    setBusy(true); setError(null);
    try { await invoke(command); if (command !== "close_permission_guide") await refresh(); }
    catch { if (mounted.current) setError("openFailed"); }
    finally { if (mounted.current) setBusy(false); }
  }
  const granted = Boolean(info?.granted && !readError);
  const image = info?.appPath ? `beluga://icon${info.appPath.split("/").map(encodeURIComponent).join("/")}` : undefined;
  return <main className="permission-guide">
    <header className="permission-guide-header" data-tauri-drag-region="deep"><h1>{t("guideTitle")}</h1></header>
    <div className="permission-guide-body">
      <div className={`permission-app-drag ${info?.appPath ? "" : "unavailable"} ${dragging ? "dragging" : ""}`} role="img" aria-label={t("dragLabel")} aria-busy={dragging}
        onPointerDown={pointerDown} onPointerMove={(event) => void pointerMove(event)} onPointerUp={() => { origin.current = undefined; }} onPointerCancel={() => { origin.current = undefined; }} onLostPointerCapture={() => { origin.current = undefined; }}>
        {image ? <img src={image} alt="" draggable={false} /> : <img src={whaleMark} alt="" draggable={false} />}
      </div>
      <h2>Beluga.app</h2><p className="permission-guide-version">{t("guideVersion")}</p>
      <ol className="permission-steps"><li>{t("guideStepOne")}</li><li>{t("guideStepTwo")}</li></ol>
      <p className={`permission-state ${granted ? "granted" : ""}`} role="status"><span className={`dot ${granted ? "ready" : ""}`} />{t(readError ?? (!info ? "checkingPermissions" : granted ? "permissionReady" : "waitingPermission"))}</p>
      <p className="permission-guide-note">{t("guideNote")}</p>
      {(error || info?.error) && <div className="permission-guide-error" role="alert">{t(error ?? "bundleRequired")}{info?.error && <details><summary>{t("diagnostics")}</summary>{info.error}</details>}</div>}
      <div className="permission-guide-actions">
        {granted ? <button className="button accent" disabled={busy} onClick={() => void action("close_permission_guide")}>{t("done")}</button> : <button className="button" disabled={busy} onClick={() => void action("open_accessibility_settings")}>{t("openSystemSettings")}</button>}
        <button className="text-button" disabled={busy} onClick={() => void action("reveal_current_application")}>{t("showFinder")}</button>
      </div>
    </div>
  </main>;
}
