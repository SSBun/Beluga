import { useEffect, useState } from "react";
import { useLanguage } from "../../../../src/i18n";
import "./examples.css";

type Example = [description: string, command: string, flags: string[]];

function CopyExample({ page, index, command }: { page: string; index: number; command: string }) {
  const { t } = useLanguage();
  const [state, setState] = useState<"idle" | "pending" | "done" | "failed">("idle");
  useEffect(() => {
    if (state !== "done" && state !== "failed") return;
    const timer = window.setTimeout(() => setState("idle"), 2000);
    return () => window.clearTimeout(timer);
  }, [state]);
  async function copy() {
    if (!window.belugaCopyExample || state === "pending") return;
    setState("pending");
    try {
      await window.belugaCopyExample(page, index);
      setState("done");
    } catch {
      setState("failed");
    }
  }
  const label = t(state === "done" ? "exampleCopied" : state === "failed" ? "historyPickerCopyError" : "exampleCopy");
  return <button type="button" disabled={state === "pending"} aria-label={`${label} ${command}`}
    onMouseDown={(event) => event.preventDefault()}
    onClick={(event) => { event.stopPropagation(); void copy(); }}>
    <code>{command}</code><span aria-live="polite">{label}</span>
  </button>;
}

export function Examples({ page, options }: { page: string; options: string[] }) {
  const { t } = useLanguage();
  const [rows, setRows] = useState<Example[]>([]);
  useEffect(() => {
    let active = true;
    void window.belugaExamples?.(page).then((items) => {
      if (active) setRows(items);
    }).catch(() => {});
    return () => { active = false; };
  }, [page]);
  const matches = rows.map(([description, command, flags], index) => ({ description, command, flags, index }))
    .filter(({ flags }) => !options.length || options.some((name) => flags.includes(name)));
  if (!matches.length) return null;
  return <section className="doc-examples">
    <small>{t("docExamples")} · tldr-pages · CC BY 4.0</small>
    {matches.map(({ description, command, index }) => <div key={index}>
      <p>{description}</p>
      <CopyExample page={page} index={index} command={command} />
    </div>)}
  </section>;
}
