import React, { useRef } from "react";
import { useLanguage } from "./i18n";

type Tone =
  | "command"
  | "option"
  | "string"
  | "field"
  | "variable"
  | "operator"
  | "plain";
const parts =
  /\$\{(?:[0-9]+(?::[^{}]*)?|cwd|project|git\.branch|date|time)\}|\\.|['"]|\s+|[|;&]+|[^$\\'"\s|;&]+|\$/gu;

function highlight(template: string) {
  let quote = "";
  let command = true;
  let wordStart = true;
  return Array.from(template.matchAll(parts), ([value], index) => {
    let tone: Tone = "plain";
    if (value.startsWith("${")) {
      tone = /^\$\{\d/.test(value) ? "field" : "variable";
    } else if (quote) {
      tone = "string";
      if (value === quote) quote = "";
    } else if (value === '"' || value === "'") {
      quote = value;
      tone = "string";
    } else if (/^[|;&]/.test(value)) {
      tone = "operator";
    } else if (!/^\s/.test(value)) {
      if (command) tone = "command";
      else if (wordStart && /^-./.test(value)) tone = "option";
    }
    wordStart = !quote && (/^\s/.test(value) || tone === "operator");
    if (tone === "operator") command = true;
    else if (!wordStart) command = false;
    return (
      <span key={index} className={`token-${tone}`}>
        {value}
      </span>
    );
  });
}

export function TemplateEditor({
  value,
  onChange,
}: {
  value: string;
  onChange: (next: string) => void;
}) {
  const { t } = useLanguage();
  const editor = useRef<HTMLTextAreaElement>(null);
  const overlay = useRef<HTMLPreElement>(null);
  function syncScroll() {
    const input = editor.current;
    if (input && overlay.current) {
      overlay.current.scrollTop = input.scrollTop;
      overlay.current.scrollLeft = input.scrollLeft;
    }
  }
  React.useLayoutEffect(syncScroll, [value]);
  function add(token: string) {
    const input = editor.current;
    if (!input) return;
    const start = input.selectionStart,
      end = input.selectionEnd;
    if (value.length + token.length - (end - start) > input.maxLength) return;
    onChange(value.slice(0, start) + token + value.slice(end));
    input.focus();
    requestAnimationFrame(() => {
      input.setSelectionRange(start + token.length, start + token.length);
      syncScroll();
    });
  }
  const used = new Set(
    Array.from(value.matchAll(/\$\{(\d+)(?::[^{}]*)?\}/g), (m) => Number(m[1])),
  );
  let next = 1;
  while (used.has(next)) next++;
  return (
    <div className="template-control">
      <label htmlFor="snippet-template">{t("commandTemplate")}</label>
      <div className="template-code">
        <pre aria-hidden="true" ref={overlay}>
          {highlight(value)}
          {"\u200b"}
        </pre>
        <textarea
          id="snippet-template"
          ref={editor}
          required
          rows={4}
          maxLength={4096}
          autoCorrect="off"
          autoCapitalize="off"
          spellCheck={false}
          dir="ltr"
          value={value}
          placeholder={'git commit -m "${1:feat}: ${2:description}"${0}'}
          onChange={(e) => onChange(e.target.value)}
          onScroll={syncScroll}
        />
      </div>
      <div className="template-tokens">
        {[
          `${"${"}${next}}`,
          "${0}",
          "${cwd}",
          "${project}",
          "${git.branch}",
          "${date}",
          "${time}",
        ].map((token) => (
          <button
            key={token}
            type="button"
            disabled={token === "${0}" && used.has(0)}
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => add(token)}
          >
            {token}
          </button>
        ))}
      </div>
    </div>
  );
}
