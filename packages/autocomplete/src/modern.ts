import type { useLanguage } from "../../../src/i18n";
import { makeArray } from "@beluga/shared/utils";
import { Suggestion, Option } from "@beluga/shared/internal";

export const isModernScheme = (value: unknown) => value === "modern";

export function modernSuggestionLabel(suggestion: Suggestion): string {
  const names = makeArray(suggestion.displayName || suggestion.name || "").join(
    ", ",
  );
  const args = (suggestion.args || [])
    .filter((arg) => arg.name)
    .map((arg) => {
      const name = arg.isVariadic ? `${arg.name}...` : arg.name;
      return arg.isOptional ? `[${name}]` : `<${name}>`;
    })
    .join(" ");
  return args ? `${names} ${args}` : names;
}

export function modernSuggestionHint(
  suggestion: Suggestion & Pick<Option, "isRepeatable">,
  t: ReturnType<typeof useLanguage>["t"],
): string {
  // The footer owns descriptions. Rows only show compact, distinct metadata.
  if (suggestion.deprecated) return t("deprecated");
  if (suggestion.type === "option") {
    if (
      suggestion.isRepeatable === true ||
      (typeof suggestion.isRepeatable === "number" &&
        suggestion.isRepeatable > 1)
    ) {
      return t("repeatable");
    }
    const defaultValue =
      suggestion.args?.length === 1 ? suggestion.args[0].default : undefined;
    if (
      typeof defaultValue === "string" &&
      /^[\w.-]{1,6}$/.test(defaultValue)
    ) {
      return t("defaultValue", { value: defaultValue });
    }
  }
  return "";
}

export function modernListWidth(
  suggestions: Suggestion[],
  font: string,
  maxWidth: number,
  t: ReturnType<typeof useLanguage>["t"],
  rowChrome = 35,
): number {
  const context = document.createElement("canvas").getContext("2d");
  const limit = Math.max(120, Math.min(380, maxWidth));
  if (!context) return Math.min(240, limit);
  context.font = font;
  let width = 200;
  for (const suggestion of suggestions) {
    const nameWidth = context.measureText(
      modernSuggestionLabel(suggestion),
    ).width;
    const hint = modernSuggestionHint(suggestion, t);
    const hintWidth = hint ? context.measureText(hint).width + 5 : 0;
    // Match the Classic icon size, icon margin, and left padding.
    width = Math.max(width, nameWidth + hintWidth + rowChrome);
    if (width >= limit) return Math.ceil(limit);
  }
  return Math.ceil(Math.min(limit, width));
}
