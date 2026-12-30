import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {useAlternatePageUtils} from '@docusaurus/theme-common/internal';
import getApp from '@/i18n/get-app';
import palette from '@/i18n/palette';
import shell from '@/i18n/shell';
import {isLocale, type Locale, type LocaleChoice} from './i18n';

/* The handbook's answer to the SPA's lib/i18n-react.tsx. The web UI's
 * components ask for their labels by the SPA's keys; the handbook reads
 * them from the SPA's own catalogues of its shell and its search popup
 * and its app buttons
 * (admin-ui/app/src/i18n/{shell,palette,get-app}.ts), so "More", "Language" and the rest say exactly what they say on the box,
 * in the reader's language. The language is the page's locale, and
 * choosing another opens this page's copy in it. */
const words = {...shell, ...palette, ...getApp};
type WordKey = keyof typeof words;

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

export function useT(): (key: WordKey, vars?: Record<string, string | number>) => string {
  const locale = useLocale();
  return (key, vars = {}) => {
    const text = words[key][locale];
    const plain: string = typeof text === 'string' ? text : (text as {other: string}).other;
    return plain.replace(/\{(\w+)\}/g, (whole, name: string) => String(vars[name] ?? whole));
  };
}
