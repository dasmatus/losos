import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {useAlternatePageUtils} from '@docusaurus/theme-common/internal';
import shell from '@/i18n/shell';
import {isLocale, type Locale, type LocaleChoice} from './i18n';

/* The handbook's answer to the SPA's lib/i18n-react.tsx. The web UI's
 * components ask for their labels by the SPA's keys; the handbook reads
 * them from the SPA's own shell catalogue (admin-ui/app/src/i18n/shell.ts),
 * so "More", "Language" and the rest say exactly what they say on the box,
 * in the reader's language. The language is the page's locale, and
 * choosing another opens this page's copy in it. */
type ShellKey = keyof typeof shell;

export function useLocale(): Locale {
  const {currentLocale} = useDocusaurusContext().i18n;
  return isLocale(currentLocale) ? currentLocale : 'en';
}

export function useLocaleChoice(): [LocaleChoice, (next: LocaleChoice) => void] {
  const locale = useLocale();
  const alternate = useAlternatePageUtils();
  return [
    locale,
    (next) => {
      if (next === 'auto' || next === locale) return;
      window.location.assign(alternate.createUrl({locale: next, fullyQualified: false}));
    },
  ];
}

export function useT(): (key: ShellKey, vars?: Record<string, string | number>) => string {
  const locale = useLocale();
  return (key, vars = {}) => {
    const text = shell[key][locale];
    const plain: string = typeof text === 'string' ? text : (text as {other: string}).other;
    return plain.replace(/\{(\w+)\}/g, (whole, name: string) => String(vars[name] ?? whole));
  };
}
