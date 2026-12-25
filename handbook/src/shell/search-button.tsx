import React, {type ReactNode} from 'react';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useIsBrowser from '@docusaurus/useIsBrowser';
import {PaletteButton} from '@/palette/button';
import {SHORTCUT_ARIA, shortcutLabel} from '@/palette/store';
import {useT} from '@/lib/i18n-react';

/* The web UI's search button. The built page has a link to the search page
 * in its place, for a browser that runs no scripts: that page then lists
 * every page (src/theme/SearchPage). */
export default function SearchButton({onOpen}: {onOpen?: () => void}): ReactNode {
  const t = useT();
  const isBrowser = useIsBrowser();
  const page = useBaseUrl('/search');
  return (
    <PaletteButton
      label={isBrowser ? t('palette.open', {shortcut: shortcutLabel()}) : t('palette.title')}
      render={isBrowser ? undefined : <Link to={page} />}
      onOpen={onOpen}
      aria-haspopup={isBrowser ? 'dialog' : undefined}
      aria-keyshortcuts={isBrowser ? SHORTCUT_ARIA : undefined}
    />
  );
}
