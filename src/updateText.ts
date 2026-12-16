import { useLanguage, type MessageKey } from "./i18n";

type UpdateKey<K> = K extends `updater_${infer Name}` ? Name : never;

export function useUpdateText() {
  const { t } = useLanguage();
  return (key: UpdateKey<MessageKey>, values?: Record<string, string>) =>
    t(`updater_${key}`, values);
}
