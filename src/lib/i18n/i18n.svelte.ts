import en from '../../../locales/en.json';

/**
 * French text is the translation key; other languages are looked up in `locales/<lang>.json`.
 * The active language is reactive state, so components re-render when it changes.
 */
export type Language = 'fr' | 'en';
export const LANGUAGES: readonly Language[] = ['fr', 'en'];

export type Vars = Record<string, string | number>;

const catalogs: Record<Exclude<Language, 'fr'>, Record<string, string>> = {
  en: en as Record<string, string>,
};

let current = $state<Language>('fr');

export function getLanguage(): Language {
  return current;
}

export function setLanguage(language: Language): void {
  current = language;
  if (typeof document !== 'undefined') document.documentElement.lang = language;
}

/** French if the system locale is French, English for anything else. */
export function detectLanguage(locale: string | undefined | null): Language {
  return locale?.trim().toLowerCase().startsWith('fr') ? 'fr' : 'en';
}

export function interpolate(text: string, vars?: Vars): string {
  if (!vars) return text;
  return text.replace(/\{(\w+)\}/g, (match, name: string) =>
    Object.hasOwn(vars, name) ? String(vars[name]) : match,
  );
}

/**
 * Translate a French source string. Always pass the key as a string literal:
 * `npm run i18n:check` finds keys by reading the source code.
 */
export function t(key: string, vars?: Vars): string {
  const text = current === 'fr' ? key : (catalogs[current][key] ?? key);
  return interpolate(text, vars);
}
