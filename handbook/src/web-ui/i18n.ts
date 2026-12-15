/* The handbook's answer to the SPA's lib/i18n.ts: the language names and
 * types the web UI's language picker imports, without the SPA's language
 * store or its whole message catalogue. The handbook's language is its
 * address (/sk/, /de/), which Docusaurus owns (i18n-react.tsx). */
export type {MessageKey} from '@/i18n';

export type Locale = 'en' | 'sk' | 'de';
export type LocaleChoice = Locale | 'auto';

export const LOCALES: readonly Locale[] = ['en', 'sk', 'de'];

/* Each language named in itself, as in the SPA. */
export const LOCALE_NAMES: Record<Locale, string> = {
  en: 'English',
  sk: 'Slovenčina',
  de: 'Deutsch',
};

export function isLocale(value: unknown): value is Locale {
  return value === 'en' || value === 'sk' || value === 'de';
}
