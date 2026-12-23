import React, {type ReactElement, type ReactNode} from 'react';
import {useAlternatePageUtils} from '@docusaurus/theme-common/internal';
import {toggleVariants} from '@/components/ui/toggle-group';
import {KeylineIcon, type IconComponent} from '@/lib/icon';
import {LOCALE_NAMES, LOCALES} from '@/lib/i18n';
import {useLocale, useT} from '@/lib/i18n-react';
import {ArrowRight, Language, PanelLeft, X} from '@keyline-icons/react';

/* The sidebar's controls for a browser without JavaScript: the same looks
 * over a checkbox, a radio button or a <details>, which open and close by
 * themselves. The stylesheets read their state (src/css/plain.css, and
 * src/plugins/no-js/ for the colours and the rail). Each stands in a
 * <noscript> beside the control it replaces, which carries `hb-js`. */

export type Choice = {value: string; label: string; icon: IconComponent};

export function PlainTheme({choices}: {choices: Choice[]}): ReactNode {
  const t = useT();
  const item = toggleVariants({size: 'icon', className: 'relative rounded-[calc(var(--control-radius)-2px)]'});
  return (
    <noscript>
      <div
        role="radiogroup"
        aria-label={t('ui.theme.label')}
        className="inline-flex w-fit items-center gap-0.5 rounded-control border border-line bg-sunk p-0.5"
      >
        {choices.map(({value, label, icon}) => (
          <label key={value} title={label} className={`hb-choice ${item}`}>
            <input
              type="radio"
              name="hb-theme"
              id={`hb-theme-${value}`}
              aria-label={label}
              defaultChecked={value === 'system'}
            />
            <KeylineIcon icon={icon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          </label>
        ))}
      </div>
    </noscript>
  );
}

export function PlainLanguages(): ReactNode {
  const t = useT();
  const current = useLocale();
  const alternate = useAlternatePageUtils();
  return (
    <noscript>
      <details className="hb-languages" name="hb-languages">
        <summary
          title={t('ui.language.label')}
          className="inline-flex h-[34px] items-center gap-1.5 rounded-control border border-line bg-sunk pr-2 pl-2 text-faint hover:text-ink"
        >
          <KeylineIcon icon={Language} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <span className="text-[12.5px] text-ink max-sm:hidden">{LOCALE_NAMES[current]}</span>
        </summary>
        <div>
          {LOCALES.map((locale) => (
            <a
              key={locale}
              lang={locale}
              href={alternate.createUrl({locale, fullyQualified: false})}
              aria-current={locale === current ? 'true' : undefined}
            >
              {LOCALE_NAMES[locale]}
            </a>
          ))}
        </div>
      </details>
    </noscript>
  );
}

/** Folds the sidebar to its rail of glyphs, where `search` replaces the field. */
export function PlainRail({search}: {search: ReactNode}): ReactNode {
  const label = useT()('shell.nav.collapse');
  return (
    <noscript>
      <label
        title={label}
        className="hb-choice hb-rail relative ml-auto flex size-8 shrink-0 items-center justify-center rounded-control text-muted transition-colors duration-150 hover:bg-surface hover:text-ink group-data-[collapsible=icon]/sidebar:ml-0"
      >
        <input type="checkbox" id="hb-rail" aria-label={label} />
        <KeylineIcon icon={PanelLeft} size={17} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </label>
      <span className="hb-rail-search">{search}</span>
    </noscript>
  );
}

/** The first row of the phone's sheet (DrawerContent in the web UI), in
 * place of the sidebar's header. */
export function PlainSheetHead({title, search}: {title: string; search: ReactNode}): ReactNode {
  const close = useT()('ui.dismiss');
  return (
    <noscript>
      <div className="hb-sheet-head">
        <div aria-hidden="true" className="mx-auto h-1 w-10 shrink-0 rounded-full bg-line" />
        <div className="mt-3 mb-3 flex h-8 shrink-0 items-center gap-1.5 pl-2">
          <span className="min-w-0 flex-1 truncate pb-3.5 text-[14px] font-semibold text-ink">{title}</span>
          {search}
          <a
            href="#_"
            aria-label={close}
            className="flex size-8 items-center justify-center rounded-control text-muted hover:bg-surface hover:text-ink"
          >
            <KeylineIcon icon={X} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          </a>
        </div>
      </div>
    </noscript>
  );
}

/** Opens and closes a chapter; `action` is the sidebar's own button, drawn
 * as the label it is given. */
export function PlainFold({label, open, action}: {
  label: string;
  open: boolean;
  action: (render: ReactElement, children: ReactNode) => ReactNode;
}): ReactNode {
  return (
    <noscript>
      {action(
        <label className="hb-choice" />,
        <>
          <input type="checkbox" className="hb-fold" aria-label={label} defaultChecked={open} />
          <KeylineIcon icon={ArrowRight} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </>,
      )}
    </noscript>
  );
}
