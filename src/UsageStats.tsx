import React, { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ErrorFeedback, useLanguage } from "./i18n";
import "./usage.css";

const sources = {
  history: "smartHistory",
  file: "usageFiles",
  command: "usageCommands",
  snippet: "snippets",
} as const;
type Source = keyof typeof sources;
type Metric = "uses" | "chars";
type Day = { day: string; uses: number; chars: number };
type Stats = {
  enabled: boolean;
  private: boolean;
  rows: (Day & { source: Source })[];
};

function localDate(date: Date) {
  return [
    date.getFullYear(),
    String(date.getMonth() + 1).padStart(2, "0"),
    String(date.getDate()).padStart(2, "0"),
  ].join("-");
}

function summarize(rows: Stats["rows"], period: number) {
  const today = new Date();
  today.setHours(12, 0, 0, 0);
  const start = new Date(today);
  if (period) start.setDate(start.getDate() - period + 1);
  else if (rows.length)
    start.setTime(new Date(`${rows[0].day}T12:00:00`).getTime());
  const days = new Map<string, Day>();
  for (
    const cursor = new Date(start);
    cursor <= today;
    cursor.setDate(cursor.getDate() + 1)
  ) {
    const day = localDate(cursor);
    days.set(day, { day, uses: 0, chars: 0 });
  }
  const counts = { history: 0, file: 0, command: 0, snippet: 0 };
  let uses = 0,
    chars = 0;
  for (const row of rows) {
    const day = days.get(row.day);
    if (!day) continue;
    counts[row.source] += row.uses;
    day.uses += row.uses;
    day.chars += row.chars;
    uses += row.uses;
    chars += row.chars;
  }
  const series = Array.from(days.values());
  return {
    series,
    counts,
    uses,
    chars,
    active: series.filter((day) => day.uses > 0).length,
  };
}

export function UsageStats() {
  const { t, language } = useLanguage();
  const [stats, setStats] = useState<Stats>();
  const [period, setPeriod] = useState(7);
  const [metric, setMetric] = useState<Metric>("uses");
  const [hover, setHover] = useState<string>();
  const [confirm, setConfirm] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const revision = useRef(0);
  const chart = useRef<HTMLDivElement>(null);
  const refresh = useCallback(async (action = "read", enabled?: boolean) => {
    const request = ++revision.current;
    if (action !== "read") setBusy(true);
    try {
      const data = await invoke<Stats>("usage_stats", { action, enabled });
      if (revision.current === request) {
        setStats(data);
        setError("");
      }
      if (action === "clear") setConfirm(false);
    } catch (cause) {
      if (revision.current === request) setError(String(cause));
    } finally {
      if (action !== "read") setBusy(false);
    }
  }, []);
  useEffect(() => {
    const update = () => {
      if (!document.hidden) void refresh();
    };
    void refresh();
    document.addEventListener("visibilitychange", update);
    window.addEventListener("focus", update);
    const timer = setInterval(() => {
      if (document.hasFocus()) update();
    }, 15000);
    return () => {
      ++revision.current;
      document.removeEventListener("visibilitychange", update);
      window.removeEventListener("focus", update);
      clearInterval(timer);
    };
  }, [refresh]);
  const { series, counts, uses, chars, active } = React.useMemo(
    () => summarize(stats?.rows ?? [], period),
    [stats, period],
  );
  useEffect(() => {
    if (chart.current) chart.current.scrollLeft = chart.current.scrollWidth;
    setHover(undefined);
  }, [period, series.length, Boolean(uses)]);
  const format = (n: number) => n.toLocaleString(language);
  const date = new Intl.DateTimeFormat(language, {
    month: "short",
    day: "numeric",
  });
  const detailed = new Intl.DateTimeFormat(language, { dateStyle: "medium" });
  const seconds = chars / 4;
  const duration = (n: number, unit: string) =>
    n.toLocaleString(language, { style: "unit", unit, unitDisplay: "short" });
  const time =
    seconds < 60
      ? duration(seconds, "second")
      : seconds < 3600
        ? duration(Math.floor(seconds / 60), "minute")
        : `${duration(Math.floor(seconds / 3600), "hour")} ${duration(Math.floor(seconds / 60) % 60, "minute")}`;
  const max = series.reduce((m, d) => Math.max(m, d[metric]), 1);
  const describe = (day: Day) =>
    `${detailed.format(new Date(day.day + "T12:00:00"))} · ${t("usageCount")} ${format(day.uses)} · ${t("usageChars")} ${format(day.chars)}`;
  const selected = series.find((d) => d.day === hover);
  if (!stats)
    return error ? <ErrorFeedback error={error} /> : <p>{t("loading")}</p>;
  return (
    <div className="usage">
      <div className="usage-toolbar">
        <span className="status-label">
          <span
            className={`dot ${stats.enabled && !stats.private ? "ready" : ""}`}
          />
          {t(
            stats.private
              ? "privateMode"
              : stats.enabled
                ? "usageLocal"
                : "usagePaused",
          )}
        </span>
        <div className="usage-period">
          {[7, 30, 0].map((days) => (
            <button
              key={days}
              aria-pressed={period === days}
              onClick={() => setPeriod(days)}
            >
              {days ? t("historyDays", { days }) : t("usageAll")}
            </button>
          ))}
        </div>
      </div>
      <div className="usage-cards">
        {(
          [
            ["usageCount", format(uses)],
            ["usageChars", format(chars)],
            ["usageTime", time],
            ["usageDays", format(active)],
          ] as const
        ).map(([key, value]) => (
          <div key={key}>
            <span>{t(key)}</span>
            <strong>{value}</strong>
          </div>
        ))}
      </div>
      {uses ? (
        <>
          <section className="usage-panel">
            <div className="usage-toolbar">
              <h2>{t("usageTrend")}</h2>
              <select
                className="language-select"
                aria-label={t("usageTrend")}
                value={metric}
                onChange={(event) => setMetric(event.target.value as Metric)}
              >
                <option value="uses">{t("usageCount")}</option>
                <option value="chars">{t("usageChars")}</option>
              </select>
            </div>
            <div className="usage-detail">
              {selected ? describe(selected) : t("usageEstimate")}
            </div>
            <div className="usage-scroll" ref={chart}>
              <div
                className="usage-chart"
                style={{ minWidth: series.length * 14 }}
              >
                {series.map((day, index) => (
                  <div
                    key={day.day}
                    tabIndex={0}
                    role="img"
                    aria-label={describe(day)}
                    className="usage-day"
                    onMouseEnter={() => setHover(day.day)}
                    onMouseLeave={() => setHover(undefined)}
                    onFocus={() => setHover(day.day)}
                    onBlur={() => setHover(undefined)}
                  >
                    <div>
                      <i style={{ height: `${(day[metric] / max) * 100}%` }} />
                    </div>
                    {(series.length <= 7 || index % 5 === 2) && (
                      <span>
                        {date.format(new Date(day.day + "T12:00:00"))}
                      </span>
                    )}
                  </div>
                ))}
              </div>
            </div>
          </section>
          <section className="usage-panel">
            <h2>{t("usageSources")}</h2>
            {(Object.keys(sources) as Source[]).map((source) => (
              <div className={`usage-source ${source}`} key={source}>
                <span>{t(sources[source])}</span>
                <div>
                  <i style={{ width: `${(100 * counts[source]) / uses}%` }} />
                </div>
                <span>{format(counts[source])}</span>
                <span>
                  {(counts[source] / uses).toLocaleString(language, {
                    style: "percent",
                  })}
                </span>
              </div>
            ))}
          </section>
        </>
      ) : (
        <section className="usage-panel usage-empty">
          <h2>{t("usageEmpty")}</h2>
          <p>{t("usageFirst")}</p>
        </section>
      )}
      <section className="setting-group">
        <div className="setting-row">
          <div className="setting-copy">
            <h3>{t("usageRecord")}</h3>
            <p id="usage-privacy">{t("usagePrivacy")}</p>
          </div>
          <button
            role="switch"
            aria-checked={stats.enabled}
            aria-label={t("usageRecord")}
            aria-describedby="usage-privacy"
            className={`switch ${stats.enabled ? "is-on" : ""}`}
            disabled={busy}
            onClick={() => void refresh("set", !stats.enabled)}
          >
            <span />
          </button>
        </div>
        <div className="setting-row">
          {confirm && (
            <button className="button" onClick={() => setConfirm(false)}>
              {t("cancel")}
            </button>
          )}
          <button
            className="text-button usage-delete"
            disabled={busy || !stats.rows.length}
            onClick={() => (confirm ? void refresh("clear") : setConfirm(true))}
          >
            {t(confirm ? "usageConfirm" : "usageClear")}
          </button>
        </div>
      </section>
      {error && <ErrorFeedback error={error} />}
    </div>
  );
}
