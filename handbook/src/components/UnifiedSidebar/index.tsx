import * as React from 'react';
import {translate} from '@docusaurus/Translate';
import useDocusaurusContext from '@docusaurus/useDocusaurusContext';
import {useThemeConfig} from '@docusaurus/theme-common';
import {useAlternatePageUtils} from '@docusaurus/theme-common/internal';
import IconLanguage from '@theme/Icon/Language';
import IconExternalLink from '@theme/Icon/ExternalLink';
import type {
  PropSidebarItem,
  PropSidebarItemCategory,
  PropSidebarItemLink,
} from '@docusaurus/plugin-content-docs';
import {ArrowRight, BookOpen, Compass, Grid2x2, Home, LibraryBig, TriangleAlert, Wrench} from '@keyline-icons/react';

import {SidebarProvider, Sidebar, SidebarContent, SidebarFooter, useSidebar, SidebarMenu, SidebarMenuItem, SidebarMenuButton, SidebarMenuIcon, SidebarMenuSub, SidebarMenuSubItem, SidebarMenuSubButton} from '@/components/ui/sidebar';
import {BottomNav, type BottomNavTab} from '@/components/ui/bottom-nav';
import {AppleBottomNav} from '@/components/ui/bottom-nav-apple';
import {Collapsible, CollapsibleTrigger, CollapsibleContent} from '@/components/ui/collapsible';
import {isApplePlatform, useWebPlatform} from '@/lib/web-platform';
import {KeylineIcon, type IconComponent} from '@/lib/icon';
import {useT} from '@/lib/i18n-react';
import {setLocale} from '@/lib/i18n';
import {useSiteLink} from '@/lib/site';

import SearchBar from '@theme/SearchBar';

import '@site/src/css/ported.css';

/* The handbook's docs sidebar, drawn with the admin UI's own components.
 *
 * It replaces the Infima menu after hydration (theme/DocSidebar); the server
 * HTML and a reader without JavaScript keep the old menu and the #hb-nav
 * sheet. Docusaurus hands over the same generated sidebar the old menu drew,
 * so this is a translation of shape, not a second source of navigation.
 *
 * The top level follows handbook/sidebars.ts: a link (Welcome) then the
 * chapters. The icon list below mirrors that order; a fixed list is less
 * fragile than reading labels, and the bottom bar shows the same tiles as
 * the full panel. Below 768px the admin components turn the panel into a
 * bottom bar and a sheet of their own. */

/* The icon packages are installed once for the handbook and once beside the
 * admin UI, so TypeScript sees two copies of the same prop types. The
 * components from admin-ui/app/src want their own copy; this narrows a
 * keyline icon to it without changing the component at runtime. */
function adminIcon(icon: unknown): IconComponent {
  return icon as IconComponent;
}

/* The top-level entries of handbook/sidebars.ts, in order. */
const TOP_ICONS: readonly IconComponent[] = [
  adminIcon(Home),
  adminIcon(Compass),
  adminIcon(Grid2x2),
  adminIcon(BookOpen),
  adminIcon(TriangleAlert),
  adminIcon(LibraryBig),
  adminIcon(Wrench),
];

function topIcon(index: number, item: PropSidebarItem): IconComponent {
  return TOP_ICONS[index] ?? adminIcon(item.type === 'category' ? BookOpen : Home);
}

/* Drop the query and hash, and a non-root trailing slash, so a link and the
 * path Docusaurus reports compare cleanly. */
function cleanPath(value: string): string {
  const withoutSuffix = value.split(/[?#]/, 1)[0] ?? value;
  return withoutSuffix.length > 1 ? withoutSuffix.replace(/\/+$/, '') : withoutSuffix;
}

function isSamePath(href: string, path: string): boolean {
  return cleanPath(href) === cleanPath(path);
}

function isWithin(path: string, href: string): boolean {
  const current = cleanPath(path);
  const base = cleanPath(href);
  return current === base || current.startsWith(base === '/' ? '/' : `${base}/`);
}

/** Whether the current page is the entry or sits under it. */
function containsPath(item: PropSidebarItem, path: string): boolean {
  if (item.type === 'link') return isSamePath(item.href, path);
  if (item.type === 'category') {
    if (item.href !== undefined && isWithin(path, item.href)) return true;
    return item.items.some((child) => containsPath(child, path));
  }
  return false;
}

/** The first destination under an entry, for a category with no page. */
function firstHref(item: PropSidebarItem): string | undefined {
  if (item.type === 'link') return item.href;
  if (item.type !== 'category') return undefined;
  if (item.href !== undefined) return item.href;
  for (const child of item.items) {
    const href = firstHref(child);
    if (href !== undefined) return href;
  }
  return undefined;
}

/* A nested category is flattened: the panel is shallow enough that one more
 * fold would hide more than it saves. Each link appears once. */
function childLinks(items: readonly PropSidebarItem[]): PropSidebarItemLink[] {
  const links: PropSidebarItemLink[] = [];
  const seen = new Set<string>();
  const add = (item: PropSidebarItemLink): void => {
    if (seen.has(item.href)) return;
    seen.add(item.href);
    links.push(item);
  };
  const walk = (item: PropSidebarItem): void => {
    if (item.type === 'link') {
      add(item);
      return;
    }
    if (item.type !== 'category') return;
    if (item.href !== undefined) add({type: 'link', href: item.href, label: item.label});
    item.items.forEach(walk);
  };
  items.forEach(walk);
  return links;
}

function bottomTabs(sidebar: readonly PropSidebarItem[], path: string): BottomNavTab[] {
  const tabs: BottomNavTab[] = [];
  const firstLinkIndex = sidebar.findIndex((item) => item.type === 'link');
  const firstLink = firstLinkIndex >= 0 ? (sidebar[firstLinkIndex] as PropSidebarItemLink) : undefined;
  if (firstLink !== undefined) {
    tabs.push({
      key: `link-${firstLink.href}`,
      to: firstLink.href,
      label: firstLink.label,
      icon: topIcon(firstLinkIndex, firstLink),
      active: isSamePath(firstLink.href, path),
    });
  }
  sidebar.forEach((item, index) => {
    if (item.type !== 'category' || tabs.length >= 4) return;
    const to = item.href ?? firstHref(item);
    if (to === undefined) return;
    tabs.push({
      key: `category-${index}`,
      to,
      label: item.label,
      icon: topIcon(index, item),
      active: containsPath(item, path),
    });
  });
  return tabs.slice(0, 4);
}

/* The offline search sits at the foot of the panel, under the navigation:
 * one search entry point on every width. On a phone it renders inside the
 * sheet, so opening More shows it, and the top bar needs no second search
 * button. */
function PanelSearch(): React.ReactNode {
  return (
    <div className="hb-sidebar-search">
      <SearchBar />
    </div>
  );
}

/* The foot of the phone sheet, and only the phone sheet: a reader on a
 * phone has one way into the menu (the bottom bar's More), so the languages
 * and the outside links the desktop keeps in the top bar, and the no-JS
 * sheet lists, are gathered here. Renders null on the desktop panel, which
 * has no second language list. Mirrors the no-JS Sheet in
 * theme/DocSidebar/Desktop/Content: useDocusaurusContext().i18n,
 * useAlternatePageUtils().createUrl({locale, fullyQualified: false}) for
 * each language, the current language marked aria-current="page", and
 * navbar items with href+label opened in a new tab. */
function MoreFooter(): React.ReactNode {
  const {isMobile} = useSidebar();
  const {
    i18n: {currentLocale, locales, localeConfigs},
  } = useDocusaurusContext();
  const alternate = useAlternatePageUtils();
  const links = useThemeConfig().navbar.items.filter(
    (item): item is {href: string; label: string} =>
      typeof item['href'] === 'string' && typeof item['label'] === 'string',
  );

  if (!isMobile) return null;

  const languagesLabel = translate({
    id: 'theme.navbar.mobileLanguageDropdown.label',
    message: 'Languages',
    description: 'The label for the mobile language switcher dropdown',
  });

  return (
    <SidebarFooter className="hb-unified__more">
      <div className="hb-unified__more-group">
        <h2 className="hb-unified__more-heading">
          <IconLanguage width={16} height={16} />
          {languagesLabel}
        </h2>
        <ul className="hb-unified__more-list">
          {locales.map((locale) => (
            <li key={locale}>
              <a
                href={alternate.createUrl({locale, fullyQualified: false})}
                lang={localeConfigs[locale]?.htmlLang}
                aria-current={locale === currentLocale ? 'page' : undefined}
              >
                {localeConfigs[locale]?.label ?? locale}
              </a>
            </li>
          ))}
        </ul>
      </div>
      {links.length > 0 && (
        <ul className="hb-unified__more-list hb-unified__more-links">
          {links.map((link) => (
            <li key={link.href}>
              <a href={link.href} target="_blank" rel="noopener noreferrer">
                {link.label}
                <IconExternalLink width={14} height={14} />
              </a>
            </li>
          ))}
        </ul>
      )}
    </SidebarFooter>
  );
}

/** The rounded-square glyph tile at the start of an entry. */
function Glyph({icon, active = false}: {icon: IconComponent; active?: boolean}): React.ReactNode {
  return (
    <SidebarMenuIcon active={active}>
      <KeylineIcon icon={icon} size={13} strokeWidth={1.5} color="currentColor" />
    </SidebarMenuIcon>
  );
}

function SubLink({
  href,
  label,
  icon,
  path,
}: {
  href: string;
  label: string;
  icon: IconComponent;
  path: string;
}): React.ReactNode {
  const link = useSiteLink();
  const active = isSamePath(href, path);
  return (
    <SidebarMenuSubItem>
      <SidebarMenuSubButton
        isActive={active}
        render={link(href, {'aria-current': active ? 'page' : undefined})}
      >
        <Glyph icon={icon} active={active} />
        <span className="truncate">{label}</span>
      </SidebarMenuSubButton>
    </SidebarMenuSubItem>
  );
}

function Entry({
  item,
  path,
  index,
  overview,
}: {
  item: PropSidebarItem;
  path: string;
  index: number;
  overview: string;
}): React.ReactNode {
  const link = useSiteLink();
  const icon = topIcon(index, item);

  if (item.type === 'link') {
    const active = isSamePath(item.href, path);
    return (
      <SidebarMenuItem>
        <SidebarMenuButton
          isActive={active}
          render={link(item.href, {'aria-current': active ? 'page' : undefined})}
        >
          <Glyph icon={icon} active={active} />
          <span className="truncate">{item.label}</span>
        </SidebarMenuButton>
      </SidebarMenuItem>
    );
  }

  if (item.type !== 'category') return null;

  const category: PropSidebarItemCategory = item;
  const open = containsPath(category, path);
  const children = childLinks(category.items).filter((child) => child.href !== category.href);
  return (
    <SidebarMenuItem>
      <Collapsible defaultOpen={open}>
        <CollapsibleTrigger render={<SidebarMenuButton className={open ? 'font-medium' : undefined} />}>
          <Glyph icon={icon} />
          <span className="truncate">{category.label}</span>
          <KeylineIcon
            icon={adminIcon(ArrowRight)}
            size={14}
            strokeWidth={1.5}
            color="currentColor"
            aria-hidden="true"
            className="ml-auto transition-transform duration-200 in-data-[panel-open]:rotate-90"
          />
        </CollapsibleTrigger>
        <CollapsibleContent>
          <SidebarMenuSub>
            {category.href !== undefined && (
              <SubLink href={category.href} label={overview} icon={adminIcon(BookOpen)} path={path} />
            )}
            {children.map((child) => (
              <SubLink key={child.href} href={child.href} label={child.label} icon={adminIcon(BookOpen)} path={path} />
            ))}
          </SidebarMenuSub>
        </CollapsibleContent>
      </Collapsible>
    </SidebarMenuItem>
  );
}

export default function UnifiedSidebar({sidebar, path}: {sidebar: readonly PropSidebarItem[]; path: string}): React.ReactNode {
  const {i18n} = useDocusaurusContext();
  const t = useT();
  const platform = useWebPlatform();

  React.useEffect(() => {
    const current = i18n.currentLocale;
    if (current === 'en' || current === 'sk' || current === 'de') setLocale(current);
  }, [i18n.currentLocale]);

  const navLabel = translate({
    id: 'theme.docs.sidebar.navAriaLabel',
    message: 'Docs sidebar',
    description: 'The ARIA label for the sidebar navigation',
  });
  const mobileTitle = translate({
    id: 'theme.docs.sidebar.mobileTitle',
    message: 'Handbook',
    description: 'The title of the phone sheet that holds the docs sidebar',
  });
  const overview = translate({
    id: 'theme.docs.sidebar.categoryOverview',
    message: 'Overview',
    description: "The link to a category's own page",
  });
  const tabs = bottomTabs(sidebar, path);

  return (
    <SidebarProvider className="hb-unified" defaultOpen>
      {isApplePlatform(platform) ? (
        <AppleBottomNav label={navLabel} tabs={tabs} />
      ) : (
        <BottomNav label={navLabel} tabs={tabs} />
      )}
      <Sidebar
        collapsible="none"
        aria-label={navLabel}
        mobileTitle={mobileTitle}
        closeLabel={t('ui.dismiss')}
        className="hb-unified__panel"
      >
        <SidebarContent>
          <SidebarMenu>
            {sidebar.map((item, index) => (
              <Entry
                key={item.key ?? (item.type === 'link' || item.type === 'category' ? item.href : undefined) ?? `${item.type}-${index}`}
                item={item}
                path={path}
                index={index}
                overview={overview}
              />
            ))}
          </SidebarMenu>
        </SidebarContent>
        <MoreFooter />
        <PanelSearch />
      </Sidebar>
    </SidebarProvider>
  );
}
