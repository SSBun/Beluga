import React, { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { useLanguage } from "./i18n";
import "./sync.css";

const labels = {
  general: "general",
  shortcuts: "shortcuts",
  snippets: "snippets",
  extensions: "extTitle",
} as const;
type Group = keyof typeof labels;
type Options = { groups: Group[]; auto: boolean };
type Status = {
  config:
    | (Options & { folder: string; device: string; plain_id?: string | null })
    | null;
  last: number | null;
  devices: number;
  error: string | null;
  conflict: {
    id: string;
    group: Group;
    name: string;
    a: unknown;
    b: unknown;
  } | null;
};
const call = <T,>(action: string, data?: unknown) =>
  invoke<T>("device_sync", { action, data });

export function SyncSettings() {
  const { t, language } = useLanguage();
  const [status, setStatus] = useState<Status>();
  const [options, setOptions] = useState<Options>({
    groups: ["general", "shortcuts"],
    auto: true,
  });
  const [mode, setMode] = useState<
    "create" | "join" | "reveal" | "disconnect"
  >();
  const [plain, setPlain] = useState(false);
  const [confirmed, setConfirmed] = useState(false);
  const [key, setKey] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const generation = useRef(0);
  useEffect(() => {
    const refresh = async () => {
      const id = generation.current;
      try {
        const next = await call<Status>("status");
        if (id === generation.current) setStatus(next);
      } catch (e) {
        if (id === generation.current) setError(String(e));
      }
    };
    void refresh();
    const timer = setInterval(refresh, 5000);
    return () => {
      generation.current++;
      clearInterval(timer);
    };
  }, []);
  const config = status?.config;
  const plaintext = config ? Boolean(config.plain_id) : plain;
  const conflict = status?.conflict;
  const { groups, auto } = config ?? options;
  function cancel() {
    setKey("");
    setConfirmed(false);
    setPlain(false);
    setMode(undefined);
    setError("");
  }
  async function run(action: string, data?: unknown) {
    generation.current++;
    setBusy(true);
    setError("");
    try {
      if (action === "generate" || action === "reveal") {
        setKey(await call<string>(action));
        setMode(action === "generate" ? "create" : "reveal");
      } else {
        const next = await call<Status>(action, data);
        setStatus(next);
        if (next.config || action === "disconnect") cancel();
      }
    } catch (e) {
      setError(String(e));
    } finally {
      generation.current++;
      setBusy(false);
    }
  }
  function change(next: Options) {
    if (config) void run("options", next);
    else setOptions(next);
  }
  const failure = error || status?.error;
  return (
    <div className="device-sync">
      <p className="page-description">
        {t(plaintext ? "syncPlainRisk" : "syncIntro")}
      </p>
      <fieldset disabled={busy} aria-busy={busy}>
        <section className="setting-section">
          <div className="setting-group">
            <div className="setting-row">
              <div className="setting-copy">
                <h3>{t("syncFormat")}</h3>
              </div>
              {config ? (
                <strong>{t(plaintext ? "syncPlain" : "syncEncrypted")}</strong>
              ) : (
                <select
                  className="language-select"
                  aria-label={t("syncFormat")}
                  disabled={!!mode || !status}
                  value={plaintext ? "plain" : "encrypted"}
                  onChange={(e) => {
                    setPlain(e.target.value === "plain");
                    setError("");
                  }}
                >
                  <option value="encrypted">{t("syncEncrypted")}</option>
                  <option value="plain">{t("syncPlain")}</option>
                </select>
              )}
            </div>
            <div className="setting-row">
              <div className="setting-copy">
                <h3>{config ? t("folder") : t("deviceSync")}</h3>
                <p>
                  {config
                    ? config.folder
                    : t(status ? "historyShortcutOff" : "loading")}
                </p>
                {config && status?.last && (
                  <p>
                    {t("syncLast", {
                      time: new Date(status.last * 1000).toLocaleString(
                        language,
                      ),
                      count: status.devices,
                    })}
                  </p>
                )}
              </div>
              {status && !mode && (
                <div className="row-actions">
                  {config ? (
                    <button
                      className="button"
                      disabled={!groups.length}
                      onClick={() => run("run")}
                    >
                      {t("syncNow")}
                    </button>
                  ) : (
                    <>
                      <button
                        className="button"
                        onClick={() =>
                          plaintext ? setMode("create") : run("generate")
                        }
                      >
                        {t("syncCreate")}
                      </button>
                      <button
                        className="button"
                        onClick={() => setMode("join")}
                      >
                        {t("syncJoin")}
                      </button>
                    </>
                  )}
                </div>
              )}
            </div>
            {mode && (
              <div className="sync-editor">
                {mode === "disconnect" ? (
                  <p>{t(plaintext ? "syncPlainStop" : "syncStopHint")}</p>
                ) : plaintext ? (
                  <label className="sync-consent">
                    <input
                      type="checkbox"
                      checked={confirmed}
                      onChange={(e) => setConfirmed(e.target.checked)}
                    />
                    {t("syncPlainConfirm")}
                  </label>
                ) : (
                  <>
                    <label>
                      {t("syncKey")}
                      <input
                        type={mode === "join" ? "password" : "text"}
                        autoComplete="off"
                        spellCheck={false}
                        value={key}
                        readOnly={mode !== "join"}
                        onChange={(e) => setKey(e.target.value)}
                        onFocus={(e) => e.target.select()}
                      />
                    </label>
                    <p>{t("syncKeyHint")}</p>
                  </>
                )}
                <div className="row-actions">
                  <button className="button" onClick={cancel}>
                    {t("cancel")}
                  </button>
                  {mode === "disconnect" ? (
                    <button
                      className="button"
                      onClick={() => run("disconnect")}
                    >
                      {t("syncStop")}
                    </button>
                  ) : (
                    mode !== "reveal" && (
                      <button
                        className="button"
                        disabled={
                          (plaintext ? !confirmed : !key.trim()) ||
                          !groups.length
                        }
                        onClick={() =>
                          run(
                            mode,
                            plaintext
                              ? { groups, auto, plaintext: true, confirmed }
                              : { groups, auto, key },
                          )
                        }
                      >
                        {t("syncChoose")}
                      </button>
                    )
                  )}
                </div>
              </div>
            )}
            {failure && (
              <p role="alert">
                {t(
                  failure === "mode"
                    ? "syncMismatch"
                    : failure === "key"
                      ? "syncWrongKey"
                      : failure === "keychain"
                        ? "syncKeychain"
                        : failure === "exists"
                          ? "syncExists"
                          : "syncFailure",
                )}
              </p>
            )}
            {busy && <p role="status">{t("loading")}</p>}
          </div>
        </section>
        {conflict && (
          <section className="setting-section">
            <h2>
              {t("syncConflict")} · {t(labels[conflict.group])}
            </h2>
            <div className="setting-group sync-editor">
              <strong>{conflict.name}</strong>
              {[conflict.a, conflict.b].map((value, index) => (
                <div className="setting-row" key={index}>
                  <pre>
                    {value == null
                      ? t("delete")
                      : JSON.stringify(value, null, 2)}
                  </pre>
                  <button
                    className="button"
                    onClick={() =>
                      run("resolve", { id: conflict.id, second: index === 1 })
                    }
                  >
                    {t("syncKeep")}
                  </button>
                </div>
              ))}
            </div>
          </section>
        )}
        <section className="setting-section">
          <h2>{t("syncData")}</h2>
          <div className="setting-group">
            {(Object.keys(labels) as Group[]).map((group) => (
              <div className="setting-row" key={group}>
                <div className="setting-copy">
                  <h3>{t(labels[group])}</h3>
                  {group === "general" && (
                    <p>
                      {[t("language"), t("scheme"), t("docPreview")].join(
                        " · ",
                      )}
                    </p>
                  )}
                </div>
                <button
                  className={`switch ${groups.includes(group) ? "is-on" : ""}`}
                  role="switch"
                  aria-label={t(labels[group])}
                  aria-checked={groups.includes(group)}
                  onClick={() =>
                    change({
                      auto,
                      groups: groups.includes(group)
                        ? groups.filter((k) => k !== group)
                        : [...groups, group],
                    })
                  }
                >
                  <span />
                </button>
              </div>
            ))}
            <div className="setting-row">
              <div className="setting-copy">
                <h3>{t("syncAuto")}</h3>
              </div>
              <button
                className={`switch ${auto ? "is-on" : ""}`}
                role="switch"
                aria-label={t("syncAuto")}
                aria-checked={auto}
                onClick={() => change({ groups, auto: !auto })}
              >
                <span />
              </button>
            </div>
          </div>
          <p className="section-note">{t("syncPrivacy")}</p>
          {config && !mode && (
            <div className="row-actions">
              {!plaintext && (
                <button className="button" onClick={() => run("reveal")}>
                  {t("syncKey")}
                </button>
              )}
              <button className="button" onClick={() => setMode("disconnect")}>
                {t("syncStop")}
              </button>
            </div>
          )}
        </section>
      </fieldset>
    </div>
  );
}
