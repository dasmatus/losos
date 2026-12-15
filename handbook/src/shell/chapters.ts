import {usePluginData} from '@docusaurus/useGlobalData';
import {useLocation} from '@docusaurus/router';
import type {IconComponent} from '@/lib/icon';
import {BookOpen, Code, Home, Layers, List, Rocket, TriangleAlert} from '@keyline-icons/react';
import type {PageList, PageListEntry} from '@site/src/plugins/page-list';

/* The handbook's places, for the sidebar and the phone's bottom bar: the
 * Welcome page, then one fold per chapter, read from the page list the
 * build makes (src/plugins/page-list.ts), so every page, in every
 * language, has its frame drawn from one source, the docs/ tree. */
export type Chapter = {
  key: string;
  label: string;
  to: string;
  icon: IconComponent;
  /** The glyph's name from the page list: home, start, manual, … */
  iconName: string;
  pages: PageListEntry[];
};

export function glyphFor(name: string | null): IconComponent {
  switch (name) {
    case 'home':
      return Home;
    case 'start':
      return Rocket;
    case 'types':
      return Layers;
    case 'manual':
      return BookOpen;
    case 'trouble':
      return TriangleAlert;
    case 'reference':
      return List;
    default:
      return Code;
  }
}

export function useChapters(): Chapter[] {
  const {groups} = usePluginData('hb-page-list') as PageList;
  return groups.flatMap((group) =>
    group.label === null
      ? group.pages.map((page) => ({
          key: page.permalink,
          label: page.title,
          to: page.permalink,
          icon: glyphFor(page.icon),
          iconName: page.icon ?? '',
          pages: [],
        }))
      : [
          {
            key: group.permalink ?? group.label,
            label: group.label,
            to: group.permalink ?? group.pages[0]?.permalink ?? '/',
            icon: glyphFor(group.icon),
            iconName: group.icon ?? '',
            pages: group.pages,
          },
        ],
  );
}

/* A page is current when the address is its own, with or without the
 * trailing slash Docusaurus may add. */
export function useIsCurrent(): (to: string) => boolean {
  const {pathname} = useLocation();
  const here = pathname.replace(/\/$/, '');
  return (to) => to.replace(/\/$/, '') === here;
}
