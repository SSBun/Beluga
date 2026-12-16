import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ErrorFeedback, useLanguage } from "./i18n";

const actions = [
  ["palette", "historyPickerPalette"],
  ["history", "historyShortcut"],
  ["prediction", "acceptPrediction"],
] as const;
type Action = typeof actions[number][0];
type Bindings = Record<Action, string>;
const defaults: Bindings = { palette: "G", history: "R", prediction: "Xn" };
const display = (key: string) => /^F\d/.test(key) ? key : `Ctrl+${key.replace("X", "X → ")}`;

export function ShortcutSettings() {
  const { t } = useLanguage();
  const [bindings, setBindings] = useState<Bindings>();
  const [pending, setPending] = useState(false);
  const [error, setError] = useState("");
  const [recording, setRecording] = useState<Action>();
  const [prefix, setPrefix] = useState(false);
  const [notice, setNotice] = useState<"shortcutUnsupported" | "shortcutTaken">();

  function record(action?: Action) {
    setRecording(action);
    setPrefix(false);
    setNotice(undefined);
  }

  useEffect(() => {
    let active = true;
    void invoke<Bindings>("history_settings", { action: "shortcuts", data: null }).then(
      value => { if (active) setBindings(value); },
      reason => { if (active) setError(String(reason)); },
    );
    const cancel = () => record();
    window.addEventListener("blur", cancel);
    return () => { active = false; window.removeEventListener("blur", cancel); };
  }, []);

  async function save(data: Bindings) {
    record();
    setPending(true);
    setError("");
    try {
      setBindings(await invoke<Bindings>("history_settings", { action: "saveShortcuts", data, expected: bindings }));
    } catch (reason) {
      setError(String(reason));
    } finally {
      setPending(false);
    }
  }

  function capture(event: React.KeyboardEvent<HTMLButtonElement>, action: Action) {
    if (recording !== action || !bindings || event.key === "Tab") return;
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape") return record();
    if (event.repeat || ["Control", "Alt", "Shift", "Meta"].includes(event.key)) return;
    const letter = /^[a-zA-Z]$/.test(event.key) ? event.key.toUpperCase() : "";
    let key = "";
    if (!event.altKey && !event.metaKey && !event.shiftKey && !event.nativeEvent.isComposing) {
      if (prefix && !event.ctrlKey && letter) key = `X${letter.toLowerCase()}`;
      if (!prefix && event.ctrlKey && letter === "X") {
        setPrefix(true);
        setNotice(undefined);
        return;
      }
      if (!prefix && event.ctrlKey && /^[ABEFGKLNOPRTUVWY]$/.test(letter)) key = letter;
      if (!prefix && !event.ctrlKey && /^F([5-9]|1[0-2])$/.test(event.key)) key = event.key;
    }
    setPrefix(false);
    if (!key) return setNotice("shortcutUnsupported");
    if (actions.some(([other]) => other !== action && bindings[other] === key)) return setNotice("shortcutTaken");
    if (key === bindings[action]) return record();
    void save({ ...bindings, [action]: key });
  }

  return <section className="setting-section">
    {error && <ErrorFeedback error={error} />}
    {bindings && <>
      <div className="setting-group">
        {actions.map(([action, label]) => {
          const off = bindings[action] === "off";
          const active = recording === action;
          const caption = off ? t("recordShortcut") : display(bindings[action]);
          return <div className="setting-row" key={action}>
            <div className="setting-copy"><h3>{t(label)}</h3></div>
            <div className="row-actions">
              <button type="button" className="button shortcut-recorder" disabled={pending}
                aria-pressed={active} aria-describedby="shortcut-instructions"
                aria-label={`${t(label)} · ${caption}`}
                onClick={event => { event.currentTarget.focus(); record(active ? undefined : action); }}
                onBlur={() => { if (active) record(); }}
                onKeyDown={event => capture(event, action)}>
                {active ? (prefix ? "Ctrl+X → …" : t("pressShortcut")) : caption}
              </button>
              <button type="button" className="text-button" disabled={pending || off}
                aria-label={`${t(label)} · ${t("disableShortcut")}`}
                onClick={() => void save({ ...bindings, [action]: "off" })}>
                {t(off ? "historyShortcutOff" : "disableShortcut")}
              </button>
            </div>
          </div>;
        })}
      </div>
      <div className="history-note">
        <p role="status" className="shortcut-notice">{notice && t(notice)}</p>
        <p id="shortcut-instructions">{t("shortcutInstructions")}</p>
        <p>{t("shortcutHint")}</p>
        <button className="button" style={{ marginTop: 12 }}
          disabled={pending || actions.every(([key]) => bindings[key] === defaults[key])}
          onClick={() => void save(defaults)}>{t("restoreShortcuts")}</button>
      </div>
    </>}
  </section>;
}
