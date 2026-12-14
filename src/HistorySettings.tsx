import React, { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ErrorFeedback, useLanguage } from "./i18n";

type Options = {
  record: boolean;
  smart: boolean;
  private: boolean;
  days: number;
  exclude: string;
  recent: string[];
};
const request = (action: string, data: unknown = null) =>
  invoke<Options>("history_settings", { action, data });

export function HistorySettings() {
  const { t, language } = useLanguage();
  const zh = language === "zh-CN";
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
  const toggle = (key: "record" | "smart" | "private", title: string) =>
    options && (
      <div className="setting-row">
        <div className="setting-copy">
          <h3>{title}</h3>
        </div>
        <button
          className={`switch ${options[key] ? "is-on" : ""}`}
          role="switch"
          aria-label={title}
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
      <h2>{zh ? "智能历史" : "Smart History"}</h2>
      {error && <ErrorFeedback error={error} />}
      {options && (
        <div className="setting-group">
          {toggle(
            "record",
            zh ? "在本机记录命令" : "Record commands on this Mac",
          )}
          {toggle(
            "smart",
            zh
              ? "根据历史记录推荐和排序"
              : "Suggest and rank commands from history",
          )}
          {toggle(
            "private",
            zh
              ? "隐私模式（直到 Beluga 重启）"
              : "Private mode until Beluga restarts",
          )}
          <div className="setting-row">
            <div className="setting-copy">
              <h3>{zh ? "保留期限" : "Retention"}</h3>
              <p>
                {zh
                  ? "到期的记录将被删除。只影响 Beluga，不改变 Shell 自身的历史。"
                  : "Expired entries are deleted. Your shell\u2019s own history is unaffected."}
              </p>
            </div>
            <select
              className="language-select"
              aria-label={zh ? "保留期限" : "Retention"}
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
                    ? `${days} ${zh ? "天" : "days"}`
                    : zh
                      ? "永久"
                      : "Forever"}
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
                {zh
                  ? `删除 ${confirm.slice(5)} 天前的记录`
                  : `Delete entries older than ${confirm.slice(5)} days`}
              </button>
              <button
                className="text-button"
                onClick={() => setConfirm(undefined)}
              >
                {zh ? "取消" : "Cancel"}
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
                {zh
                  ? "排除包含以下文本的命令，每行一条"
                  : "Exclude commands containing any of these strings, one per line"}
              </label>
              <p>
                {zh
                  ? "自动过滤常见密钥和密码格式，无法保证识别全部敏感信息。"
                  : "Common key and password patterns are filtered. Some secrets may go undetected."}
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
              {zh ? "保存" : "Save"}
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
              {zh
                ? "管理本地历史（最近 100 条）"
                : "Manage local history (latest 100)"}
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
                  {zh ? "删除" : "Delete"}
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
                ? zh
                  ? "确认清空全部记录"
                  : "Confirm deletion of all entries"
                : zh
                  ? "清空全部记录"
                  : "Clear all history"}
            </button>
            {confirm === "clear" && (
              <button
                className="text-button"
                onClick={() => setConfirm(undefined)}
              >
                {zh ? "取消" : "Cancel"}
              </button>
            )}
          </details>
        </div>
      )}
    </section>
  );
}
