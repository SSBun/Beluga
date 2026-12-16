import { readFileSync } from "node:fs";

const languages = ["en", "zh-CN", "zh-TW", "ja", "ko", "fr", "de", "es", "pt", "ru"];
function catalog(language) {
  const path = new URL(`../src/locales/${language}.json`, import.meta.url);
  return JSON.parse(readFileSync(path, "utf8"));
}

// Include literal snippet markers such as ${0} as well as named parameters.
function placeholders(text) {
  return (text.match(/\$?\{\w+\}/g) ?? []).sort().join(" ");
}

const reference = catalog("en");
const errors = [];
for (const language of languages) {
  const messages = catalog(language);
  for (const key of new Set([...Object.keys(reference), ...Object.keys(messages)])) {
    const value = messages[key];
    if (!Object.hasOwn(reference, key)) errors.push(`${language}.${key} is unexpected`);
    else if (typeof value !== "string" || !value.trim()) errors.push(`${language}.${key} is missing or empty`);
    else if (placeholders(value) !== placeholders(reference[key])) errors.push(`${language}.${key} has different placeholders`);
  }
}
if (errors.length) throw new Error(errors.join("\n"));
console.log(`Checked ${Object.keys(reference).length} messages in ${languages.length} languages.`);
