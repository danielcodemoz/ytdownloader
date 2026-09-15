import { en } from "./en";
import { pt } from "./pt";
import type { LanguageOption } from "../types";

export type MessageKey = keyof typeof en;

const dictionaries: Record<LanguageOption, Record<MessageKey, string>> = {
  en,
  pt,
};

export function translate(
  language: LanguageOption,
  key: MessageKey,
  vars?: Record<string, string | number>,
): string {
  let value = dictionaries[language][key] ?? dictionaries.en[key] ?? key;
  if (vars) {
    for (const [name, replacement] of Object.entries(vars)) {
      value = value.replaceAll(`{${name}}`, String(replacement));
    }
  }
  return value;
}

export { en, pt };
