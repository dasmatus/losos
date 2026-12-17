import React, {type ReactNode} from 'react';
import {translate} from '@docusaurus/Translate';
import {BottomNav, type BottomNavTab} from '@/components/ui/bottom-nav';
import {useT} from '@/lib/i18n-react';
import {useChapters, useIsCurrent, type Chapter} from './chapters';

/* The phone's bar along the bottom edge: the web UI's BottomNav
 * (admin-ui/app/src/components/ui/bottom-nav.tsx), with the four places a
 * reader opens the handbook for and its More, which raises the whole
 * sidebar as a sheet. It draws only on a phone, as on the box. The tabs
 * carry short names; the sidebar keeps the chapters' full ones. */
function shortName(icon: string): string | null {
  switch (icon) {
    case 'home':
      return translate({id: 'losos.tabs.home', message: 'Welcome', description: 'Bottom bar tab: the Welcome page'});
    case 'start':
      return translate({id: 'losos.tabs.start', message: 'Start', description: 'Bottom bar tab: Getting started'});
    case 'manual':
      return translate({id: 'losos.tabs.manual', message: 'Manual', description: "Bottom bar tab: Owner's manual"});
    case 'trouble':
      return translate({id: 'losos.tabs.trouble', message: 'Help', description: 'Bottom bar tab: When something goes wrong'});
    default:
      return null;
  }
}

export default function HandbookBottomNav(): ReactNode {
  const t = useT();
  const isCurrent = useIsCurrent();
  const holds = (chapter: Chapter): boolean =>
    isCurrent(chapter.to) || chapter.pages.some((page) => isCurrent(page.permalink));
  const tabs: BottomNavTab[] = useChapters().flatMap((chapter) => {
    const label = shortName(chapter.iconName);
    return label === null
      ? []
      : [{key: chapter.key, to: chapter.to, label, icon: chapter.icon, active: holds(chapter)}];
  });
  return <BottomNav label={t('ui.bottomNav.label')} tabs={tabs} />;
}
