import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ErrorFeedback, useLanguage } from "./i18n";
import ModernIcon from "../packages/autocomplete/src/components/ModernIcon";
import "./scheme.css";

type Scheme = "classic" | "modern";
const examples = [
  { name: "src/", type: "folder" },
  { name: "App.tsx", type: "file" },
  { name: "package.json", type: "file" },
  { name: "README.md", type: "file" },
];

export function SchemeSettings() {
  const { t } = useLanguage();
  const [scheme, setScheme] = useState<Scheme>("classic");
  const [ready, setReady] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState("");
  const [reload, setReload] = useState(0);
  const revision = useRef(0);
  const writing = useRef(false);
  const mounted = useRef(true);

  useEffect(() => {
    let active = true;
    mounted.current = true;
    const read = async () => {
      const current = ++revision.current;
      try {
        const value = await invoke<string>("get_completion_scheme");
        if (active && current === revision.current) {
          setScheme(value === "modern" ? "modern" : "classic");
          setReady(true); setError("");
        }
      } catch (cause) {
        if (active && current === revision.current) { setReady(false); setError(String(cause)); }
      }
    };
    const subscription = listen("completion-scheme-changed", () => { void read(); });
    void subscription.then(read).catch((cause) => { if (active) setError(String(cause)); });
    const refresh = () => { if (!writing.current) void read(); };
    window.addEventListener("focus", refresh);
    return () => {
      active = false; mounted.current = false; ++revision.current;
      window.removeEventListener("focus", refresh);
      void subscription.then((off) => off()).catch(() => {});
    };
  }, [reload]);

  async function select(next: Scheme) {
    if (!ready || writing.current || next === scheme) return;
    writing.current = true; ++revision.current;
    setSaving(true); setError("");
    try {
      await invoke("set_completion_scheme", { scheme: next });
      if (mounted.current) { ++revision.current; setScheme(next); }
    } catch (cause) {
      if (mounted.current) setError(String(cause));
    } finally {
      writing.current = false;
      if (mounted.current) setSaving(false);
    }
  }

  return <>
    <p className="page-description">{t("schemeDescription")}</p>
    <div className="scheme-options" role="group" aria-label={t("scheme")}>
      {(["classic", "modern"] as const).map((value) => <button
        key={value} type="button" data-scheme={value}
        className={`scheme-card ${scheme === value && ready ? "is-selected" : ""}`}
        aria-pressed={ready && scheme === value} disabled={!ready || saving}
        onClick={() => void select(value)}
      >
        <span className={`scheme-sample ${value}`} aria-hidden="true">
          <span className="scheme-sample-command">❯ open </span>
          <span className="scheme-sample-list">{examples.map((item, index) => <span className={`scheme-sample-row ${index === 0 ? "active" : ""}`} key={item.name}>
            {value === "modern" ? <ModernIcon {...item} active={index === 0} size={14} /> : <span className="classic-sample-icon">▣</span>}
            <span>{item.name}</span>
          </span>)}</span>
        </span>
        <span className="scheme-card-title">{value === "classic" ? "Classic" : "Modern"}<span className="scheme-choice" aria-hidden="true" /></span>
        <span className="scheme-card-description">{t(value === "classic" ? "schemeClassicDescription" : "schemeModernDescription")}</span>
      </button>)}
    </div>
    <p className="scheme-save-status" role="status">{saving ? t("schemeSaving") : ready ? t("schemeSaved") : t("loading")}</p>
    {error && <><ErrorFeedback error={error} />{!ready && <button className="text-button" onClick={() => setReload((value) => value + 1)}>{t("schemeRetry")}</button>}</>}
  </>;
}
