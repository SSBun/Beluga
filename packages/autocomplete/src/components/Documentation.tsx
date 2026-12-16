import { useEffect, useState } from "react";
import type { Annotation } from "@beluga/autocomplete-parser";
import type { Arg, Suggestion } from "@beluga/shared/internal";
import { useLanguage } from "../../../../src/i18n";
import { Examples } from "./Examples";
import "./documentation.css";

export const DOC_WIDTH = 292;
export const DOC_GAP = 6;
export type DocPosition = "left" | "right" | "bottom";

export function hasDocumentation(item?: Suggestion): item is Suggestion {
  return !!item?.name && (item.type === "option" || item.type === "subcommand");
}

// Only use parsed command names. Option values and shell input can contain secrets.
export function commandPath(annotations: Annotation[]) {
  return annotations.slice(0, -1).filter((token) => token.type === "subcommand")
    .map((token) => token.text).join(" ");
}

type Translate = ReturnType<typeof useLanguage>["t"];
function argumentType(arg: Arg, t: Translate) {
  if (arg.isCommand) return t("docCommand");
  if (arg.isScript) return t("docScript");
  if (arg.isModule) return arg.isModule;
  const templates = arg.generators?.flatMap((generator) => generator.template ?? []) ?? [];
  if (templates.includes("filepaths")) return t("docPath");
  if (templates.includes("folders")) return t("folder");
  return "";
}

function ManualExcerpt({ page, option, description }: {
  page: string;
  option: string | null;
  description?: string;
}) {
  const [text, setText] = useState<string | null>(null);
  useEffect(() => {
    if (!window.belugaManual || !/^[a-zA-Z0-9][a-zA-Z0-9._+-]{0,95}$/.test(page)) return;
    let active = true;
    const timer = window.setTimeout(() => {
      void window.belugaManual?.(page, option).then((result) => {
        if (active) setText(result);
      }).catch(() => {});
    }, 180);
    return () => { active = false; window.clearTimeout(timer); };
  }, [page, option]);
  if (!text || description?.trim().includes(text)) return null;
  return <p className="completion-doc-arg"><code>{page}(1)</code> {text}</p>;
}

export function Documentation({ item, path, position, width, maxHeight }: {
  item: Suggestion;
  path: string;
  position: DocPosition;
  width: number;
  maxHeight: number;
}) {
  const { t } = useLanguage();
  const names = [...new Set(Array.isArray(item.name) ? item.name : [item.name ?? ""])];
  const name = names.find((value) => value.startsWith("--")) ?? names[0];
  const optionName = item.type === "option" ? name : null;
  const page = (optionName ? path : [path, name].filter(Boolean).join(" ")).replace(/ /g, "-");
  const aliases = names.filter((value) => value !== name);
  const args = (item.args ?? []).map((arg) => {
    const type = argumentType(arg, t);
    const label = arg.name?.trim() || type || t("docValue");
    const value = `${label}${arg.isVariadic ? "…" : ""}`;
    const token = arg.isOptional ? `[${value}]` : `<${value}>`;
    return { token, detail: [type !== label && type, arg.description?.trim()].filter(Boolean).join(" · ") };
  });
  const option = item as Suggestion & Pick<Fig.Option, "requiresSeparator" | "requiresEquals">;
  const separator = item.separatorToAdd ?? (typeof option.requiresSeparator === "string"
    ? option.requiresSeparator : option.requiresEquals || option.requiresSeparator ? "=" : " ");
  const usage = [path, name].filter(Boolean).join(" ") + args.map(({token}, i) => {
    if (i > 0) return ` ${token}`;
    if (separator !== " " && token.startsWith("[")) return `[${separator}${token.slice(1)}`;
    return separator + token;
  }).join("");
  return (
    <aside className="completion-doc" data-position={position} aria-label={t("docPreview")}
      style={{ width, maxHeight }} key={usage}>
      <header><code>{name}</code>{aliases.length > 0 && <span aria-label={t("docAliases")}>{aliases.join(" · ")}</span>}</header>
      <div className="completion-doc-usage">
        <small>{t("docUsage")}</small>
        <code>{usage}</code>
      </div>
      {item.description?.trim() && <p>{item.description.trim()}</p>}
      {args.map(({token, detail}, index) => detail && (
        <p className="completion-doc-arg" key={index}><code>{token}</code> {detail}</p>
      ))}
      <Examples key={page} page={page} options={optionName ? names : []} />
      <ManualExcerpt key={`${page}:${optionName}`} page={page} option={optionName} description={item.description} />
    </aside>
  );
}
