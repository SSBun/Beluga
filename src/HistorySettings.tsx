import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ErrorFeedback, useLanguage } from "./i18n";

type Options = {
  record: boolean;
  smart: boolean;
  predict: boolean;
  private: boolean;
  days: number;
  exclude: string;
  recent: string[];
};
const request = (action: string, data: unknown = null) =>
  invoke<Options>("history_settings", { action, data });

export function HistorySettings() {
  const { t } = useLanguage();
  const [options, setOptions] = useState<Options>();
  const [pending, setPending] = useState(false);
  const [error, setError] = useState("");
  const [confirm, setConfirm] = useState<string>();
  useEffect(() => {
    let active = true;
    void request("read").then(
      (value) => {
        if (active) setOptions(value);
      },
      (e) => {
        if (active) setError(String(e));
      },
    );
    return () => {
      active = false;
    };
  }, []);
  async function run(action: string, data: unknown = null) {
    setPending(true);
    setError("");
    try {
      setOptions(await request(action, data));
      setConfirm(undefined);
    } catch (e) {
      setError(String(e));
    } finally {
      setPending(false);
    }
  }
  const toggle = (key: "record" | "smart" | "private" | "predict", title: string, description: string) =>
    options && (
      <div className="setting-row">
        <div className="setting-copy">
          <h3>{title}</h3>
          <p id={`history-${key}-description`}>{description}</p>
        </div>
        <button
          className={`switch ${options[key] ? "is-on" : ""}`}
          role="switch"
          aria-label={title}
          aria-describedby={`history-${key}-description`}
          aria-checked={options[key]}
          disabled={pending}
          onClick={() =>
            void run("save", {
              ...options,
              recent: undefined,
              [key]: !options[key],
            })
          }
        >
          <span />
        </button>
      </div>
    );
  return (
    <section className="history-settings">
      {error && <ErrorFeedback error={error} />}
      {options && (
        <div className="setting-group">
          {toggle(
            "record",
            t("recordCommands"),
            t("recordDescription"),
          )}
          {toggle(
            "smart",
            t("rankHistory"),
            t("rankDescription"),
          )}
          {toggle("predict", t("predictNext"), t("predictHint"))}
          <div className="setting-row">
            <div className="setting-copy"><p>{t("predictResetHint")}</p></div>
            <div className="row-actions">
              <button className="button" disabled={pending}
                onClick={() => confirm === "prediction" ? void run("resetPrediction") : setConfirm("prediction")}>
                {t(confirm === "prediction" ? "predictConfirm" : "predictReset")}
              </button>
              {confirm === "prediction" && <button className="text-button" disabled={pending} onClick={() => setConfirm(undefined)}>{t("cancel")}</button>}
            </div>
          </div>
          {toggle(
            "private",
            t("privateMode"),
            t("privateDescription"),
          )}
          <div className="setting-row">
            <div className="setting-copy">
              <h3>{t("retention")}</h3>
              <p>
                {t("retentionDescription")}
              </p>
            </div>
            <select
              className="language-select"
              aria-label={t("retention")}
              disabled={pending}
              value={options.days}
              onChange={(e) => {
                const days = Number(e.target.value);
                if (days && (!options.days || days < options.days))
                  setConfirm(`days:${days}`);
                else void run("save", { ...options, recent: undefined, days });
              }}
            >
              {[0, 7, 30, 90, 365].map((days) => (
                <option key={days} value={days}>
                  {days
                    ? t("historyDays", { days })
                    : t("forever")}
                </option>
              ))}
            </select>
          </div>
          {confirm?.startsWith("days:") && (
            <div className="setting-row">
              <button
                className="button"
                disabled={pending}
                onClick={() =>
                  void run("save", {
                    ...options,
                    recent: undefined,
                    days: Number(confirm.slice(5)),
                  })
                }
              >
                {t("deleteOlder", { days: confirm.slice(5) })}
              </button>
              <button
                className="text-button"
                onClick={() => setConfirm(undefined)}
              >
                {t("cancel")}
              </button>
            </div>
          )}
          <form
            key={options.exclude}
            className="setting-row"
            onSubmit={(e) => {
              e.preventDefault();
              void run("save", {
                ...options,
                recent: undefined,
                exclude: new FormData(e.currentTarget).get("exclude"),
              });
            }}
          >
            <div className="setting-copy">
              <label htmlFor="exclude">
                {t("excludeCommands")}
              </label>
              <p>
                {t("excludeDescription")}
              </p>
              <textarea
                id="exclude"
                name="exclude"
                rows={3}
                defaultValue={options.exclude}
                maxLength={4096}
              />
            </div>
            <button className="button" disabled={pending}>
              {t("save")}
            </button>
          </form>
          <details
            key={`${options.private}-${options.record}-${options.smart}-${options.days}-${options.exclude}`}
            className="history-list"
            onToggle={(e) => {
              if (e.currentTarget.open) void run("list");
              else setConfirm(undefined);
            }}
          >
            <summary>
              {t("manageHistory")}
            </summary>
            {options.recent.map((cmd) => (
              <div className="setting-row" key={cmd}>
                <div className="setting-copy">
                  <p>{cmd}</p>
                </div>
                <button
                  className="button"
                  disabled={pending}
                  onClick={() => void run("delete", cmd)}
                >
                  {t("delete")}
                </button>
              </div>
            ))}
            <button
              className="button"
              disabled={pending}
              onClick={() =>
                confirm === "clear" ? void run("clear") : setConfirm("clear")
              }
            >
              {confirm === "clear"
                ? t("confirmClear")
                : t("clearHistory")}
            </button>
            {confirm === "clear" && (
              <button
                className="text-button"
                onClick={() => setConfirm(undefined)}
              >
                {t("cancel")}
              </button>
            )}
          </details>
        </div>
      )}
      <div className="history-note">
        <p>{t("historyExample")}</p>
        <p>{t("privacyNote")}</p>
      </div>
    </section>
  );
}
