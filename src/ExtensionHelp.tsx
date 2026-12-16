import React, { useRef, useState } from "react";
import { useLanguage } from "./i18n";
import "./extension-help.css";

const example = JSON.stringify(
  {
    name: "mycli",
    subcommands: [
      {
        name: "deploy",
        options: [
          { name: "--env", suggestions: ["staging", "production"] },
          { name: "--config", source: "files" },
        ],
      },
    ],
  },
  null,
  2,
);

export function ExtensionHelp() {
  const { t } = useLanguage();
  const dialog = useRef<HTMLDialogElement>(null);
  const text = useRef<HTMLTextAreaElement>(null);
  const [result, setResult] = useState<"extCopied" | "extManualCopy">();
  const prompt = [
    t("extGoal"),
    t("extFormat"),
    t("extGrammar"),
    t("extTokens"),
    t("extLimits"),
    t("extSample"),
    example,
  ].join("\n\n");

  async function copy() {
    try {
      await navigator.clipboard.writeText(prompt);
      setResult("extCopied");
    } catch {
      text.current?.focus();
      text.current?.select();
      setResult("extManualCopy");
    }
  }

  return (
    <>
      <button
        type="button"
        className="ext-help-button"
        title={t("extHelp")}
        aria-label={t("extHelp")}
        aria-haspopup="dialog"
        onClick={() => {
          setResult(undefined);
          dialog.current?.showModal();
          dialog.current?.querySelector("article")?.scrollTo(0, 0);
        }}
      >
        ?
      </button>
      <dialog
        ref={dialog}
        className="ext-help"
        aria-labelledby="ext-help-title"
      >
        <header>
          <h2 id="ext-help-title">{t("extHelp")}</h2>
          <button
            type="button"
            className="button"
            onClick={() => dialog.current?.close()}
          >
            {t("done")}
          </button>
        </header>
        <article>
          <ol>
            <li>{t("extGuideCreate", { create: t("extNew") })}</li>
            <li>{t("extGuideScope")}</li>
            <li>
              {t("extGuideTry", {
                example: "mycli deploy --env pr",
                value: "production",
              })}
            </li>
          </ol>
          <h3>{t("extAgent")}</h3>
          <p>
            {t("extGuideAgent", {
              import: t("importJson"),
              json: t("extJson"),
            })}
          </p>
          <textarea
            ref={text}
            readOnly
            spellCheck={false}
            aria-label={t("extAgent")}
            value={prompt}
          />
        </article>
        <footer>
          <div role="status">{result && t(result)}</div>
          <button type="button" className="button accent" onClick={copy}>
            {t("extCopy")}
          </button>
        </footer>
      </dialog>
    </>
  );
}
