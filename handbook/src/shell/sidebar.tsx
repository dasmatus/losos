import React, {useState, type ReactNode} from 'react';
import Link from '@docusaurus/Link';
import useBaseUrl from '@docusaurus/useBaseUrl';
import {translate} from '@docusaurus/Translate';
import {useThemeConfig} from '@docusaurus/theme-common';
import SearchBar from '@theme/SearchBar';
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarHeader,
  SidebarMenu,
  SidebarMenuAction,
  SidebarMenuButton,
  SidebarMenuIcon,
  SidebarMenuItem,
  SidebarMenuSub,
  SidebarMenuSubButton,
  SidebarMenuSubItem,
  SidebarTrigger,
  useSidebar,
} from '@/components/ui/sidebar';
import {Collapsible, CollapsibleContent, CollapsibleTrigger} from '@/components/ui/collapsible';
import {KeylineIcon, type IconComponent} from '@/lib/icon';
import {ArrowRight, Search} from '@keyline-icons/react';
import {useT} from '@/lib/i18n-react';
import Brand from './brand';
import Appearance from './appearance';
import {PlainFold, PlainRail, PlainSheetHead} from './plain';
import {useChapters, useIsCurrent, type Chapter} from './chapters';

/* The handbook's sidebar, built from the web UI's own Sidebar
 * (admin-ui/app/src/components/ui/sidebar.tsx) the way the box's
 * components/app-sidebar.tsx builds the admin pages' one: the salmon and
 * the name at its head with the collapse button, the search under them,
 * one entry with a glyph tile per place, a chapter folding its pages away
 * under a chevron, and the appearance and language at its foot. Collapsed
 * it is the rail of glyphs; on a phone it is the sheet the bottom bar's
 * More raises. */

function Glyph({icon, active = false}: {icon: IconComponent; active?: boolean}) {
  return (
    <SidebarMenuIcon active={active}>
      <KeylineIcon icon={icon} size={13} strokeWidth={1.5} color="currentColor" />
    </SidebarMenuIcon>
  );
}

function Chevron() {
  return (
    <KeylineIcon
      icon={ArrowRight}
      size={14}
      strokeWidth={1.5}
      color="currentColor"
      aria-hidden="true"
      className="transition-transform duration-200 in-data-[panel-open]:rotate-90"
    />
  );
}

function Entry({chapter}: {chapter: Chapter}) {
  const t = useT();
  const isCurrent = useIsCurrent();
  const holdsCurrent = chapter.pages.some((page) => isCurrent(page.permalink));
  const active = isCurrent(chapter.to);
  const [open, setOpen] = useState(holdsCurrent || active);
  const link = (
    <SidebarMenuButton
      isActive={active}
      tooltip={chapter.label}
      render={<Link to={chapter.to} aria-current={active ? 'page' : undefined} />}
      className={holdsCurrent ? 'font-medium' : undefined}
    >
      <Glyph icon={chapter.icon} active={active || holdsCurrent} />
      <span className="group-data-[collapsible=icon]/sidebar:sr-only">{chapter.label}</span>
    </SidebarMenuButton>
  );
  const under = t('shell.nav.subEntries', {name: chapter.label});
  if (chapter.pages.length === 0) return <SidebarMenuItem>{link}</SidebarMenuItem>;
  return (
    <SidebarMenuItem>
      <Collapsible open={open} onOpenChange={setOpen}>
        {link}
        <CollapsibleTrigger
          render={<SidebarMenuAction aria-label={under} className="hb-js" />}
        >
          <Chevron />
        </CollapsibleTrigger>
        <PlainFold
          label={under}
          open={open}
          action={(render, children) => <SidebarMenuAction render={render}>{children}</SidebarMenuAction>}
        />
        <CollapsibleContent>
          <SidebarMenuSub>
            {chapter.pages.map((page) => {
              const here = isCurrent(page.permalink);
              return (
                <SidebarMenuSubItem key={page.permalink}>
                  <SidebarMenuSubButton
                    isActive={here}
                    render={<Link to={page.permalink} aria-current={here ? 'page' : undefined} />}
                    className="whitespace-normal"
                  >
                    <span>{page.title}</span>
                  </SidebarMenuSubButton>
                </SidebarMenuSubItem>
              );
            })}
          </SidebarMenuSub>
        </CollapsibleContent>
      </Collapsible>
    </SidebarMenuItem>
  );
}

function SearchButton({onPress}: {onPress?: () => void}): ReactNode {
  const label = translate({id: 'theme.SearchBar.label', message: 'Search'});
  const to = useBaseUrl('/search');
  return (
    <Link
      to={to}
      onClick={onPress}
      aria-label={label}
      title={label}
      className="flex size-8 shrink-0 items-center justify-center rounded-control text-muted transition-colors duration-150 hover:bg-surface hover:text-ink"
    >
      <KeylineIcon icon={Search} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </Link>
  );
}

export default function HandbookSidebar(): ReactNode {
  const t = useT();
  const {isMobile, state, setOpenMobile} = useSidebar();
  const chapters = useChapters();
  const title = useThemeConfig().navbar.title ?? 'Handbook';
  const rail = !isMobile && state === 'collapsed';
  return (
    <Sidebar
      id="hb-nav"
      aria-label={t('shell.nav.label')}
      mobileTitle={title}
      mobileActions={<SearchButton onPress={() => setOpenMobile(false)} />}
      closeLabel={t('ui.dismiss')}
    >
      <PlainSheetHead title={title} search={<SearchButton />} />
      {!isMobile && (
        <SidebarHeader>
          <div className="flex items-center gap-2 group-data-[collapsible=icon]/sidebar:flex-col">
            <Brand title={title} />
            <SidebarTrigger
              label={t(rail ? 'shell.nav.expand' : 'shell.nav.collapse')}
              className="hb-js ml-auto group-data-[collapsible=icon]/sidebar:ml-0"
            />
            <PlainRail search={<SearchButton />} />
          </div>
          {rail ? <SearchButton /> : <div className="hb-sidebar-search"><SearchBar /></div>}
        </SidebarHeader>
      )}
      <SidebarContent>
        <SidebarMenu>
          {chapters.map((chapter) => (
            <Entry key={chapter.key} chapter={chapter} />
          ))}
        </SidebarMenu>
      </SidebarContent>
      <SidebarFooter>
        <Appearance rail={rail} />
      </SidebarFooter>
    </Sidebar>
  );
}
