import React, { createContext, useContext, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import en from "./locales/en.json";
import zhCN from "./locales/zh-CN.json";
import zhTW from "./locales/zh-TW.json";
import ja from "./locales/ja.json";
import ko from "./locales/ko.json";
import fr from "./locales/fr.json";
import de from "./locales/de.json";
import es from "./locales/es.json";
import pt from "./locales/pt.json";
import ru from "./locales/ru.json";

export const languages = [
  { code: "en", name: "English" },
  { code: "zh-CN", name: "简体中文" },
  { code: "zh-TW", name: "繁體中文" },
  { code: "ja", name: "日本語" },
  { code: "ko", name: "한국어" },
  { code: "fr", name: "Français" },
  { code: "de", name: "Deutsch" },
  { code: "es", name: "Español" },
  { code: "pt", name: "Português" },
  { code: "ru", name: "Русский" },
] as const;
export type Language = typeof languages[number]["code"];
export type MessageKey = keyof typeof en;
export type Message = { key: MessageKey; values?: Record<string, string | number> };
const catalogs: Record<Language, Record<MessageKey, string>> = { en, "zh-CN": zhCN, "zh-TW": zhTW, ja, ko, fr, de, es, pt, ru };

function isLanguage(value: unknown): value is Language {
  return languages.some(({ code }) => code === value);
}

export function systemLanguage(preferences: readonly string[]): Language {
  for (const preference of preferences) {
    const code = preference.toLowerCase().replaceAll("_", "-");
    if (code === "zh" || code.startsWith("zh-")) {
      return /(?:^|-)(?:hant|tw|hk|mo)(?:-|$)/.test(code) ? "zh-TW" : "zh-CN";
    }
    const base = code.split("-")[0];
    if (isLanguage(base)) return base;
  }
  return "en";
}

export function translate(language: Language, key: MessageKey, values: Message["values"] = {}): string {
  const template = catalogs[language]?.[key] || en[key];
  return template.replace(/\{(\w+)\}/g, (match, name: string) => String(values[name] ?? match));
}

type LanguageContext = {
  language: Language;
  ready: boolean;
  saving: boolean;
  error: MessageKey | null;
  changeLanguage: (language: Language) => Promise<void>;
};
const Context = createContext<LanguageContext | null>(null);

export function LanguageProvider({ children, mainWindow }: { children: React.ReactNode; mainWindow: boolean }) {
  const [language, setLanguage] = useState<Language>(() => systemLanguage(navigator.languages));
  const [ready, setReady] = useState(false);
  const [saving, setSaving] = useState(false);
  const [menuRevision, setMenuRevision] = useState(0);
  const [error, setError] = useState<MessageKey | null>(null);
  const revision = useRef(0);
  const writing = useRef(false);
  const mounted = useRef(true);

  useEffect(() => {
    mounted.current = true;
    let active = true;
    const read = async () => {
      const current = ++revision.current;
      try {
        const saved = await invoke<string | null>("get_app_language");
        if (active && current === revision.current) {
          setLanguage(isLanguage(saved) ? saved : systemLanguage(navigator.languages));
          setError(null);
        }
      } catch (cause) {
        console.error("Language settings:", cause);
        if (active && current === revision.current) setError("languageLoadFailed");
      } finally {
        if (active) setReady(true);
      }
    };
    // Subscribe before reading so a change during startup cannot be missed.
    const subscription = listen("app-language-changed", () => { void read(); });
    void subscription.then(read).catch((cause) => {
      console.error("Language subscription:", cause);
      if (active) { setError("languageLoadFailed"); setReady(true); }
    });
    const refresh = () => { if (!writing.current) void read(); };
    window.addEventListener("focus", refresh);
    return () => {
      active = false; mounted.current = false; ++revision.current;
      window.removeEventListener("focus", refresh);
      void subscription.then((off) => off()).catch(() => {});
    };
  }, []);

  useEffect(() => { document.documentElement.lang = language; }, [language]);

  useEffect(() => {
    if (!mainWindow || !ready) return;
    let active = true;
    void invoke("sync_app_menu", { language }).catch((cause) => {
      console.error("App menu language:", cause);
      if (active) setError("menuSyncFailed");
    });
    return () => { active = false; };
  }, [language, mainWindow, ready, menuRevision]);

  async function changeLanguage(next: Language) {
    if (!ready || writing.current || !isLanguage(next)) return;
    writing.current = true;
    ++revision.current;
    setSaving(true); setError(null);
    try {
      await invoke("set_app_language", { language: next });
      if (mounted.current) { ++revision.current; setLanguage(next); setMenuRevision((current) => current + 1); }
    } catch (cause) {
      console.error("Language save:", cause);
      if (mounted.current) setError("languageSaveFailed");
    } finally {
      writing.current = false;
      if (mounted.current) setSaving(false);
    }
  }

  return <Context.Provider value={{ language, ready, saving, error, changeLanguage }}>{children}</Context.Provider>;
}

export function useLanguage() {
  const context = useContext(Context);
  if (!context) throw new Error("LanguageProvider is required");
  return { ...context, t: (key: MessageKey, values?: Message["values"]) => translate(context.language, key, values) };
}

export function ErrorFeedback({ error }: { error: string }) {
  const { t } = useLanguage();
  return <div className="feedback error" role="alert">{t("operationFailed")}<details><summary>{t("diagnostics")}</summary>{error}</details></div>;
}
