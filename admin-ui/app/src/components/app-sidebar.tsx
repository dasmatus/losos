import * as React from "react";
import { createPortal } from "react-dom";
import { BottomNav, type BottomNavTab } from "@/components/ui/bottom-nav";
import { AppleBottomNav } from "@/components/ui/bottom-nav-apple";
import { isApplePlatform, useWebPlatform } from "@/lib/web-platform";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { NotificationBell } from "@/components/notification-center";
import { ShellPersonMenu } from "@/components/shell-person-menu";
import { PresentingMark } from "@/components/presenting";
import { BoxStatus, boxStatusTip, useBoxStatusLine } from "@/components/box-status";
import { Tooltip, TooltipContent, TooltipProvider, TooltipTrigger } from "@/components/ui/tooltip";
import {
  Sidebar,
  SidebarContent,
  SidebarFooter,
  SidebarGroup,
  SidebarGroupLabel,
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
} from "@/components/ui/sidebar";
import type { MessageKey } from "@/lib/i18n";
import { useLocale, useT } from "@/lib/i18n-react";
import { logoFor } from "@/lib/logo";
import { paneFromPath, paneHref } from "@/lib/routes";
import { useLocation } from "react-router-dom";
import { cn } from "@/lib/utils";
import { SHORTCUT_ARIA, openPalette, shortcutLabel } from "@/palette/store";
import { paneById, paneOpen, type SettingsPaneId } from "@/screens/settings/panes";
import { canUse, heldBy, sharedApp, useMe } from "@/lib/api";
import { openInNewTab, usePinItems } from "@/components/pin-menu";
import { PinsDialog, usePins, useSavePins } from "@/components/pins-dialog";
import { pinKey, viewPin, type PinView } from "@/lib/pins";
import { contextMenu } from "@/lib/context-menu";
import { useOfficeFolderState } from "@/lib/office-folder";
import { useSiteGo, useSiteLink, useSitePath } from "@/lib/site";
import { rememberShell, shellHint } from "@/lib/shell-hint";
import { OfflineSyncStatus } from "@/offline/sync-status";
import { parseStoreView, storeHref, type StoreView } from "@/store/views";
import { GitAccount, useGitChrome } from "@/repos/session";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { ArrowRight, BookOpen, Calendar, CircleCheck, Clock, Cloud, Contacts, Delete, FileText, Folder, GitBranch, Grid2x2, HardDrive, Home, Image, Inbox, LibraryBig, ListTodo, Mail, Message, MonitorSmartphone, Pen, PinOff, Puzzle, Search, Server, Settings, Share, Shield, Star, StickyNote, Users, Workflow } from "@keyline-icons/react";

/* The one panel: every destination on this page in a single sidebar, in the
 * shape of shadcn's Sidebar ("collapses to icons"), inside the recessed box.
 *
 * Before this the page had two: the shell's five sections on the left and,
 * on any settings address, a second list of nine panes beside it. Now the
 * entries that have entries of their own fold them away under a chevron:
 *
 *   Overview
 *   Apps
 *   Documents               (a box that edits a folder of documents)
 *   Cloud               ▾   (LosOS Cloud at /cloud/files, wherever it runs)
 *     Notes, Recent, Favorites, Shared with you, Photos, Trash, Devices
 *   Storage
 *   Mesh                ▾   (the link opens Mesh; the chevron folds)
 *     Market                selling storage and compute, and disk sharing
 *     Machines              virtual machines on the mesh
 *     Managed from the edge (administrators only; the switch on Mesh)
 *   Diagrams                (LosOS Diagrams at /diagrams)
 *   Wiki                    (LosOS Wiki at /wikis, every wiki on the box)
 *   Chat                    (LosOS Chat at /chat/, wherever chat is on)
 *   Mail                    (LosOS Mail at /mail, only on the shared side)
 *   Contacts                (LosOS Contacts at /contacts, wherever LosOS Cloud runs)
 *   Calendar                (LosOS Calendar at /calendar, the same)
 *   Mesh CI                 (workflows at /ci, only on the shared side)
 *   Forum               ▾   (LosOS Forum and the blogs, wherever it runs)
 *     Categories, Latest, Blogs
 *   Settings            ▾   (a fold only; /settings opens Network)
 *     Network, Hardware, Security, Features, About, Reset
 *
 *   Pinned              ✎   (the owner's own: apps, files, repositories)
 *     Calendar
 *     plan.pdf
 *
 * LosOS Sheets has no entry here: a workbook is made in LosOS Cloud's files
 * bar, beside New document and New presentation, and opens at /sheets.
 *
 * The pins are the owner's, kept on the box (lib/pins.ts); each opens in
 * its own app, and the pencil opens the dialog that adds, orders and
 * removes them (components/pins-dialog.tsx). The palette finds them too.
 *
 * A folded entry opens by itself when the page is on one of its
 * sub-entries. The magnifier at the top opens the command palette
 * (src/palette/), as Ctrl/Cmd+Shift+P and Ctrl/Cmd+K do, which finds every
 * entry here and also the pins, apps, files in LosOS Cloud and repositories
 * in LosOS Repos.
 *
 * On a wide screen the trigger (or Ctrl/Cmd+B) narrows the panel to a rail of
 * icons — the compact rail is the intended collapsed shape. Icons share one
 * vertical column. Each names itself in a tooltip and an accessible label;
 * every collapsible section (Apps, Git, Cloud, Mesh, Settings) opens its
 * children as a flyout beside the icon. One filled current highlight: the
 * leaf, not the parent as well. Pinned files use a glyph for their kind
 * (PDF, sheet, note, …). On the rail the notification bell sits directly
 * above the account button.
 * On a phone the panel gives way to
 * a bar along the bottom edge (components/ui/bottom-nav.tsx): the first few
 * entries of TABS this person may open, then More, which raises the whole
 * panel as a sheet from the bottom. The primitives are shadcn's base
 * registry (components/ui/sidebar.tsx, on Base UI). */

interface LinkEntry {
  kind: "link";
  key: string;
  to: string;
  label: MessageKey;
  icon: IconComponent;
  /** The settings pane behind it, for matching and for "is this current". */
  pane?: SettingsPaneId;
  /** An app GET /api/me lists in `shared` while it is up: mail only while
   * the box shares its storage, chat wherever it is on, contacts wherever
   * LosOS Cloud runs. */
  shared?: string;
  /** More addresses that are this entry, besides `to` and below it. */
  also?: readonly string[];
  /** A second way into a pane already in the tree: it does not light up as
   *  current, so the pane's own entry stays the one marked. */
  shortcut?: boolean;
  /** Only an administrator sees it, whatever their sections say. */
  adminOnly?: boolean;
  /** Apps-store category: current when `/apps?view=` matches. */
  view?: StoreView;
  children?: readonly Entry[];
}

interface FoldEntry {
  kind: "fold";
  key: string;
  label: MessageKey;
  icon: IconComponent;
  /** Where the entry goes on the icon rail, where nothing unfolds. */
  railTo: string;
  children: readonly Entry[];
}

type Entry = LinkEntry | FoldEntry;

const settingsLeaf = (pane: SettingsPaneId): LinkEntry => {
  const meta = paneById(pane);
  return { kind: "link", key: pane, to: paneHref(pane), label: meta.labelKey, icon: meta.icon, pane };
};

/* A shortcut to the edge-management switch on Mesh. It reuses the pane's
 * address; the switch itself checks `me.admin` again (pane-mesh.tsx). */
const edgeManageLeaf: LinkEntry = {
  kind: "link",
  key: "edge-manage",
  to: paneHref("mesh"),
  label: "panes.mesh.manage.title",
  icon: Shield,
  pane: "mesh",
  adminOnly: true,
  shortcut: true,
};

const TREE: readonly Entry[] = [
  {
    kind: "link",
    key: "overview",
    to: "/",
    label: "shell.nav.overview",
    icon: Home,
  },
  {
    kind: "link",
    key: "apps",
    to: "/apps",
    label: "shell.nav.apps",
    icon: Grid2x2,
    pane: "apps",
    children: [
      { kind: "link", key: "apps-installed", to: storeHref("installed"), view: "installed", label: "store.view.installed", icon: CircleCheck },
      { kind: "link", key: "apps-mcp", to: storeHref("mcp"), view: "mcp", label: "store.view.mcp", icon: Puzzle },
      { kind: "link", key: "apps-services", to: storeHref("services"), view: "services", label: "store.view.services", icon: Server, adminOnly: true },
      { kind: "link", key: "apps-automation", to: storeHref("automation"), view: "automation", label: "store.view.automation", icon: Workflow, adminOnly: true },
      { kind: "link", key: "apps-files", to: storeHref("files"), view: "files", label: "store.view.files", icon: Folder, adminOnly: true },
      { kind: "link", key: "apps-media", to: storeHref("media"), view: "media", label: "store.view.media", icon: Image, adminOnly: true },
      { kind: "link", key: "apps-skills", to: storeHref("skills"), view: "skills", label: "store.view.skills", icon: StickyNote },
      { kind: "link", key: "apps-sharing", to: storeHref("sharing"), view: "sharing", label: "store.view.sharing", icon: Share },
    ],
  },
  { kind: "link", key: "documents", to: "/office/", label: "office.files.title", icon: FileText },
  {
    kind: "link",
    key: "git",
    to: "/repos",
    label: "shell.nav.git",
    icon: GitBranch,
    children: [
      { kind: "link", key: "git-repos", to: "/repos", label: "git.nav.repos", icon: BookOpen },
      { kind: "link", key: "git-issues", to: "/repos/issues", label: "git.nav.issues", icon: ListTodo },
      { kind: "link", key: "git-inbox", to: "/repos/issues/inbox", label: "tracker.nav.inbox", icon: Inbox },
      { kind: "link", key: "git-all", to: "/repos/issues/all", label: "tracker.nav.all", icon: ListTodo },
    ],
  },
  {
    kind: "link",
    key: "cloud",
    to: "/cloud/files",
    label: "shell.nav.cloud",
    icon: Cloud,
    shared: "cloud",
    // A file opened, found or edited is still in the files.
    also: ["/cloud/open", "/cloud/search", "/cloud/edit", "/cloud/office"],
    children: [
      { kind: "link", key: "cloud-notes", to: "/cloud/notes", label: "notes.title", icon: StickyNote, shared: "cloud" },
      { kind: "link", key: "cloud-recent", to: "/cloud/recent", label: "cloud.nav.recent", icon: Clock, shared: "cloud" },
      { kind: "link", key: "cloud-favorites", to: "/cloud/favorites", label: "cloud.nav.favorites", icon: Star, shared: "cloud" },
      { kind: "link", key: "cloud-shared", to: "/cloud/shared", label: "mesh.shared.title", icon: Users, shared: "cloud" },
      { kind: "link", key: "cloud-photos", to: "/cloud/photos", label: "cloud.nav.photos", icon: Image, shared: "cloud" },
      { kind: "link", key: "cloud-trash", to: "/cloud/trash", label: "cloud.nav.trash", icon: Delete, shared: "cloud" },
      { kind: "link", key: "cloud-devices", to: "/cloud/devices", label: "cloud.nav.devices", icon: MonitorSmartphone, shared: "cloud" },
    ],
  },
  { kind: "link", key: "storage", to: "/storage", label: "shell.nav.storage", icon: HardDrive, pane: "storage" },
  {
    kind: "link",
    key: "mesh",
    to: "/mesh",
    label: "shell.nav.mesh",
    icon: Share,
    pane: "mesh",
    children: [settingsLeaf("market"), settingsLeaf("machines"), edgeManageLeaf],
  },
  {
    kind: "link",
    key: "lab",
    to: "/diagrams",
    label: "shell.nav.lab",
    icon: Workflow,
  },
  {
    kind: "link",
    key: "wiki",
    to: "/wikis",
    label: "shell.nav.wiki",
    icon: LibraryBig,
  },
  {
    kind: "link",
    key: "chat",
    to: "/chat/",
    label: "shell.nav.chat",
    icon: Message,
    shared: "chat",
  },
  {
    kind: "link",
    key: "mail",
    to: "/mail",
    label: "shell.nav.mail",
    icon: Mail,
    shared: "mail",
  },
  {
    kind: "link",
    key: "contacts",
    to: "/contacts",
    label: "shell.nav.contacts",
    icon: Contacts,
    shared: "contacts",
  },
  {
    kind: "link",
    key: "calendar",
    to: "/calendar",
    label: "shell.nav.calendar",
    icon: Calendar,
    shared: "calendar",
  },
  {
    kind: "link",
    key: "ci",
    to: "/ci",
    label: "shell.nav.ci",
    icon: Workflow,
    shared: "ci",
  },
  {
    kind: "link",
    key: "forum",
    to: "/forum/",
    label: "shell.nav.forum",
    icon: Users,
    shared: "forum",
    children: [
      { kind: "link", key: "forum-categories", to: "/forum/", label: "forum.tab.categories", icon: Grid2x2, shared: "forum" },
      { kind: "link", key: "forum-latest", to: "/forum/latest", label: "forum.tab.latest", icon: Clock, shared: "forum" },
      { kind: "link", key: "forum-blogs", to: "/blog/", label: "forum.tab.blogs", icon: Pen, shared: "blog" },
    ],
  },
  {
    kind: "fold",
    key: "settings",
    label: "shell.nav.settings",
    icon: Settings,
    railTo: "/settings",
    children: (
      ["network", "look", "hardware", "statistics", "security", "account", "users", "moderation", "access", "credentials", "problems", "tag", "ai", "features", "advanced", "history", "logs", "backup", "about", "reset"] as const
    ).map(
      settingsLeaf,
    ),
  },
];

/* The entries this person may open: an administrator sees all of them,
 * anyone else the panes of their sections (GET /api/me). A hidden link's
 * own children that stay visible move up a level, so someone in the market
 * section sees Market without Mesh. A fold left empty goes. */
function allowed(entry: LinkEntry, office: boolean, shared: (app: string) => boolean, admin: boolean): boolean {
  if (entry.adminOnly === true) return admin;
  if (entry.pane !== undefined) return paneOpen(entry.pane);
  if (entry.key === "lab") return canUse("lab");
  if (entry.key === "documents") return office;
  // There only while lososd lists the app in /api/me's `shared`: mail and
  // chat while the box shares its storage, contacts and calendar with LosOS
  // Cloud.
  if (entry.shared !== undefined) return shared(entry.shared);
  return true;
}

function visible(
  entries: readonly Entry[],
  office: boolean,
  shared: (app: string) => boolean,
  admin: boolean,
): Entry[] {
  const out: Entry[] = [];
  for (const entry of entries) {
    const children = visible(entry.children ?? [], office, shared, admin);
    if (entry.kind === "fold") {
      if (children.length > 0) out.push({ ...entry, children });
    } else if (allowed(entry, office, shared, admin)) {
      out.push(entry.children === undefined ? entry : { ...entry, children });
    } else {
      out.push(...children);
    }
  }
  return out;
}

/* The phone's bottom bar, in this order: the first four of these this person
 * may open. Chat and Mail come before the box's own sections because a
 * phone is where they get used; a box without them shows Overview, Apps,
 * Storage and Mesh. Everything else is under More. */
const TABS = ["overview", "cloud", "chat", "mail", "apps", "storage", "mesh", "lab"] as const;
const TAB_COUNT = 4;

function storeViewFromSearch(search: string): StoreView {
  const query = search.startsWith("?") ? search.slice(1) : search;
  return parseStoreView(new URLSearchParams(query).get("view"));
}

function bottomTabs(tree: readonly Entry[], pathname: string, search: string, t: ReturnType<typeof useT>): BottomNavTab[] {
  const links = tree.filter((entry): entry is LinkEntry => entry.kind === "link");
  return TABS.flatMap((key) => links.filter((entry) => entry.key === key))
    .slice(0, TAB_COUNT)
    .map((entry) => ({
      key: entry.key,
      to: entry.to,
      label: t(entry.label),
      icon: entry.icon,
      // Mesh lights up for Market and Machines as well, as its fold does.
      active: isCurrent(entry, pathname, search) || containsCurrent(entry, pathname, search),
    }));
}

function isCurrent(entry: LinkEntry, pathname: string, search = ""): boolean {
  // A shortcut stays unmarked: the pane's own entry is the current one.
  if (entry.shortcut === true) return false;
  // An app of the owner's own (/apps/<id>, src/apps/) is under Apps.
  if (entry.pane === "apps" && pathname.startsWith("/apps/")) return true;
  if (entry.view !== undefined) {
    return pathname === "/apps" && storeViewFromSearch(search) === entry.view;
  }
  if (entry.pane === "apps") {
    return pathname === "/apps" && storeViewFromSearch(search) === "all";
  }
  if (entry.pane !== undefined) return paneFromPath(pathname) === entry.pane;
  // A run of Mesh CI is still Mesh CI.
  const path = pathname.replace(/(.)\/$/, "$1");
  if (entry.key === "ci") return path === "/ci" || path.startsWith("/ci/");
  // The Git fold itself is not a current page; Repositories marks `/git`
  // and a repository, so the parent and the child are never both filled.
  if (entry.key === "git") return false;
  if (entry.key === "git-repos") {
    return path === "/repos" || (path.startsWith("/repos/") && !path.startsWith("/repos/issues"));
  }
  if (entry.key === "git-issues") {
    return path === "/repos/issues" || path.startsWith("/repos/issues/p/") || path.startsWith("/repos/issues/views/");
  }
  if (entry.key === "documents") return path === "/office";
  if (entry.key === "chat") return path === "/chat" || path.startsWith("/chat/");
  // The Forum fold, like Git's, is not a page of its own: its three
  // children split the Forum's and the blogs' addresses between them.
  if (entry.key === "forum") return false;
  if (entry.key === "forum-latest") return path === "/forum/latest";
  if (entry.key === "forum-categories") return (path === "/forum" || path.startsWith("/forum/")) && path !== "/forum/latest";
  if (entry.key === "forum-blogs") return path === "/blog" || path.startsWith("/blog/");
  if (entry.key === "wiki") return path === "/wikis" || path.startsWith("/wikis/");
  if (entry.key.startsWith("cloud")) {
    return [entry.to, ...(entry.also ?? [])].some((to) => path === to || path.startsWith(`${to}/`));
  }
  return path === entry.to;
}

function containsCurrent(entry: Entry, pathname: string, search = ""): boolean {
  return (entry.children ?? []).some(
    (child) => (child.kind === "link" && isCurrent(child, pathname, search)) || containsCurrent(child, pathname, search),
  );
}

/** `footer` sits at the foot of the panel, out of the rail: LosOS Cloud
 *  puts the person's used and free space there. */
export function AppSidebar({ footer }: { footer?: React.ReactNode } = {}) {
  const t = useT();
  useLocale(); // the tree's text is read during render
  const pathname = useSitePath();
  const { search: searchParams } = useLocation();
  const { state, isMobile, setOpenMobile } = useSidebar();
  const webPlatform = useWebPlatform();
  const rail = !isMobile && state === "collapsed";
  const gitChrome = useGitChrome();
  const [railFlyout, setRailFlyout] = React.useState<string | null>(null);
  React.useEffect(() => {
    if (!rail) setRailFlyout(null);
  }, [rail]);
  const me = useMe();
  const folder = useOfficeFolderState();
  /* Until GET /api/me and the Office folder have answered, the entries
   * they decide are the ones the last page of this tab drew
   * (lib/shell-hint.ts): going from the admin page to LosOS Cloud and back
   * is a page load each way, and without it Cloud, Mail, Chat and
   * Documents would blink out and back in at every one. */
  const hint = shellHint();
  const sharedHint = me === null ? hint : null;
  const officeShown = folder === "unknown" ? (hint?.office ?? false) : folder === "yes";
  // Someone a rule of LosOS Login holds gets their account, at the top.
  const tree = React.useMemo(
    () =>
      (me?.locked?.length ?? 0) > 0
        ? [settingsLeaf("account")]
        : visible(
            TREE,
            officeShown,
            (app) => (sharedHint === null ? sharedApp(app) : sharedHint.shared.includes(app)),
            me !== null && me.admin === true,
          ),
    [me, officeShown, sharedHint],
  );
  React.useEffect(() => {
    if (me !== null && folder !== "unknown") rememberShell({ shared: me.shared ?? [], office: folder === "yes" });
  }, [me, folder]);

  // The page's own fold opens when the page changes, not at a late answer.
  const [openFolds, setOpenFolds] = React.useState<Record<string, boolean>>({});
  const drawnFor = React.useRef<string | null>(null);
  React.useEffect(() => {
    const moved = drawnFor.current !== `${pathname}?${searchParams.toString()}`;
    drawnFor.current = `${pathname}?${searchParams.toString()}`;
    setOpenFolds((current) => {
      const next = { ...current };
      for (const entry of tree) {
        const here = entry.kind === "link" && isCurrent(entry, pathname, searchParams);
        if ((here || containsCurrent(entry, pathname, searchParams)) && (moved || !(entry.key in next))) next[entry.key] = true;
      }
      return next;
    });
    if (moved) setOpenMobile(false); // a phone's panel closes once a destination is chosen
  }, [pathname, searchParams, setOpenMobile, tree]);

  const tabs = bottomTabs(tree, pathname, searchParams, t);
  const shortcut = shortcutLabel();
  const searchLabel = t("palette.open", { shortcut });

  const pins = usePins();
  const [editing, setEditing] = React.useState(false);
  const views = React.useMemo(
    () => pins.pins.map((pin) => viewPin(pin, pins.installed, pins.names)).filter((view): view is PinView => view !== null),
    [pins],
  );
  const openEditor = (): void => {
    // A phone's panel is a modal sheet of its own; it steps aside first.
    setOpenMobile(false);
    setEditing(true);
  };

  const isOpen = (key: string): boolean => openFolds[key] === true;
  const setOpen = (key: string, open: boolean): void => setOpenFolds((current) => ({ ...current, [key]: open }));

  const link = useSiteLink();
  const logo = logoFor();
  const { name: boxName, word: boxWord } = useBoxStatusLine();
  const compactTip = boxStatusTip(boxName, boxWord);
  const logoTip = rail ? compactTip : t(logo.tip);

  // The command palette's compact button: on a phone sheet's title row and,
  // on desktop, immediately left of the sidebar collapse button.
  const search = (
    <button
      type="button"
      onClick={() => {
        setOpenMobile(false);
        openPalette();
      }}
      aria-label={searchLabel}
      aria-keyshortcuts={SHORTCUT_ARIA}
      aria-haspopup="dialog"
      title={searchLabel}
      className={cn(
        "ml-auto flex size-8 shrink-0 items-center justify-center rounded-control text-muted",
        "transition-colors duration-150 hover:bg-surface hover:text-ink",
        "focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none",
        "group-data-[collapsible=icon]/sidebar:ml-0",
      )}
    >
      <KeylineIcon icon={Search} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </button>
  );

  return (
    <>
      {isApplePlatform(webPlatform) ? (
        <AppleBottomNav label={t("ui.bottomNav.label")} tabs={tabs} />
      ) : (
        <BottomNav label={t("ui.bottomNav.label")} tabs={tabs} />
      )}
      <Sidebar
        aria-label={t("shell.nav.label")}
        mobileTitle={t("shell.nav.label")}
        mobileActions={search}
        closeLabel={t("ui.dismiss")}
        // The Apple shell's provider (App.tsx) supplies the frosted glass
        // settings; the nav renders as their surface. Phones keep the sheet.
        glass={isApplePlatform(webPlatform) && !isMobile}
      >
        {!isMobile && (
          <SidebarHeader>
            <div className="flex items-center gap-2 group-data-[collapsible=icon]/sidebar:flex-col">
              <TooltipProvider>
                <Tooltip>
                  <TooltipTrigger
                    render={link("/", {
                      "aria-label": logoTip,
                      className:
                        "inline-flex shrink-0 rounded-full focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent",
                    })}
                  >
                    <img src={logo.url} alt="LosOS" width={32} height={32} className="size-8" />
                  </TooltipTrigger>
                  <TooltipContent side="right" align="center" className="max-w-[22rem]" data-testid="sidebar-logo-tip">
                    {logoTip}
                  </TooltipContent>
                </Tooltip>
              </TooltipProvider>
              <div className="min-w-0 flex-1 group-data-[collapsible=icon]/sidebar:hidden">
                <BoxStatus />
              </div>
              {search}
              <SidebarTrigger
                label={t(rail ? "shell.nav.expand" : "shell.nav.collapse")}
                className="group-data-[collapsible=icon]/sidebar:size-8"
              />
            </div>
          </SidebarHeader>
        )}

        <SidebarContent>
          <RailFlyoutOpen.Provider value={{ id: railFlyout, setId: setRailFlyout }}>
          <SidebarMenu>
            {tree.map((entry) => (
              <TopEntry
                key={entry.key}
                entry={entry}
                pathname={pathname}
                search={searchParams}
                rail={rail}
                open={isOpen(entry.key)}
                onOpenChange={(open) => setOpen(entry.key, open)}
              />
            ))}
          </SidebarMenu>
          </RailFlyoutOpen.Provider>
          {/* Signed out there is nothing to show; the box keeps the list,
              and a box that did not send one (an older build) gets none. */}
          {(pins.status === "ready" || pins.pins.length > 0) && heldBy().length === 0 && (
            <PinnedSection views={views} pathname={pathname} rail={rail} onEdit={openEditor} />
          )}
        </SidebarContent>

        <SidebarFooter>
          {footer !== undefined && !rail && <div>{footer}</div>}
          <OfflineSyncStatus compact={rail} />
          {/* On the rail the bell sits directly above the account button;
              expanded, they stay a row: the person, then the bell. */}
          <GitAccount />
          <div
            data-testid="sidebar-account-footer"
            className={cn("flex gap-1", rail ? "flex-col-reverse items-center" : "flex-row items-center")}
          >
            {gitChrome === "matrix" ? null : <ShellPersonMenu />}
            <PresentingMark />
            <NotificationBell />
          </div>
        </SidebarFooter>
      </Sidebar>
      <PinsDialog open={editing} onOpenChange={setEditing} />
    </>
  );
}

function PinnedSection({
  views,
  pathname,
  rail,
  onEdit,
}: {
  views: readonly PinView[];
  pathname: string;
  rail: boolean;
  onEdit: () => void;
}) {
  const t = useT();
  const { pins } = usePins();
  const { busy, save } = useSavePins();
  const items = usePinItems();
  const link = useSiteLink();
  // On the rail an empty section is nothing to point at.
  if (views.length === 0 && rail) return null;

  return (
    <SidebarGroup role="group" className="mt-2" aria-label={t("pins.title")} data-pins>
      {/* On the rail the label is gone; a hairline keeps the pins apart
          from the sections above them. */}
      <div aria-hidden="true" className="mx-2 mb-1.5 hidden h-px bg-line group-data-[collapsible=icon]/sidebar:block" />
      <div className="flex items-center group-data-[collapsible=icon]/sidebar:hidden">
        <SidebarGroupLabel className="flex-1 pb-1">{t("pins.title")}</SidebarGroupLabel>
        <button
          type="button"
          onClick={onEdit}
          aria-label={t("pins.edit")}
          title={t("pins.edit")}
          className={cn(
            "mr-1 flex size-6 items-center justify-center rounded-[6px] text-faint",
            "transition-[background-color,color] duration-150 hover:bg-surface hover:text-ink",
            "focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none",
          )}
        >
          <KeylineIcon icon={Pen} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </button>
      </div>
      {views.length === 0 ? (
        <button
          type="button"
          onClick={onEdit}
          className={cn(
            "mx-1 rounded-control border border-dashed border-line px-2.5 py-2 text-left",
            "text-[12.5px] leading-snug text-muted transition-colors duration-150 hover:border-accent/45 hover:text-ink",
          )}
        >
          {t("pins.empty")}
        </button>
      ) : (
        <SidebarMenu>
          {views.map((view) => {
            const name = view.labelKey !== null ? t(view.labelKey) : view.label;
            const active = view.inApp && pathname === view.href;
            const pin = pins.find((candidate) => pinKey(candidate) === view.key) ?? null;
            return (
              <SidebarMenuItem
                key={view.key}
                ref={contextMenu(() => ({ label: name, sections: [[items.newTab(() => openInNewTab(view.href))], [items.pin(pin)]] }))}
              >
                  <SidebarMenuButton
                    isActive={active}
                    tooltip={view.detail !== null ? `${name} · ${view.detail}` : name}
                    render={
                      view.inApp ? (
                        link(view.href, {
                          "aria-current": active ? "page" : undefined,
                          ...(view.fileType !== undefined ? { "data-file-type": view.fileType } : {}),
                        })
                      ) : (
                        <a
                          href={view.href}
                          title={view.detail === null ? name : `${name} · ${view.detail}`}
                          {...(view.fileType !== undefined ? { "data-file-type": view.fileType } : {})}
                          {...(view.newTab ? { target: "_blank", rel: "noreferrer noopener" } : {})}
                        />
                      )
                    }
                  >
                    <Glyph icon={view.icon} active={active} />
                    <span className="group-data-[collapsible=icon]/sidebar:sr-only">{name}</span>
                  </SidebarMenuButton>
                <SidebarMenuAction
                  aria-label={t("pins.unpin", { name })}
                  disabled={busy}
                  onClick={() => void save(pins.filter((pin) => pinKey(pin) !== view.key))}
                  className="opacity-0 group-focus-within/menu-item:opacity-100 group-hover/menu-item:opacity-100 max-md:opacity-100"
                >
                  <KeylineIcon icon={PinOff} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
                </SidebarMenuAction>
              </SidebarMenuItem>
            );
          })}
        </SidebarMenu>
      )}
    </SidebarGroup>
  );
}

interface TopEntryProps {
  entry: Entry;
  pathname: string;
  search: string;
  rail: boolean;
  open: boolean;
  onOpenChange: (open: boolean) => void;
}

function Glyph({ icon, active = false }: { icon: IconComponent; active?: boolean }) {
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

function railDestinations(
  entry: Entry,
  t: ReturnType<typeof useT>,
): { key: string; to: string; label: string; icon: IconComponent; view?: StoreView }[] {
  const children = (entry.children ?? []).filter((child): child is LinkEntry => child.kind === "link");
  const parentTo = entry.kind === "fold" ? entry.railTo : entry.to;
  const parentAlreadyListed = children.some((child) => child.to === parentTo);
  const parent = parentAlreadyListed
    ? []
    : [{ key: `${entry.key}-self`, to: parentTo, label: t(entry.label), icon: entry.icon }];
  return [
    ...parent,
    ...children.map((child) => ({
      key: child.key,
      to: child.to,
      label: t(child.label),
      icon: child.icon,
      view: child.view,
    })),
  ];
}

const RailFlyoutOpen = React.createContext<{
  id: string | null;
  setId: (id: string | null) => void;
}>({ id: null, setId: () => {} });

function RailFlyout({
  label,
  icon,
  active,
  destinations,
  testId,
}: {
  label: string;
  icon: IconComponent;
  active: boolean;
  destinations: readonly { key: string; to: string; label: string; icon: IconComponent; view?: StoreView }[];
  testId: string;
}) {
  const t = useT();
  const go = useSiteGo();
  const flyout = React.useContext(RailFlyoutOpen);
  const flyoutRef = React.useRef(flyout);
  flyoutRef.current = flyout;
  const trigger = React.useRef<HTMLDivElement>(null);
  const hideTimer = React.useRef<number>(0);
  const open = flyout.id === testId;
  const [box, setBox] = React.useState<DOMRect | null>(null);

  const show = (): void => {
    window.clearTimeout(hideTimer.current);
    flyout.setId(testId);
  };
  const hideSoon = (): void => {
    window.clearTimeout(hideTimer.current);
    hideTimer.current = window.setTimeout(() => {
      if (flyoutRef.current.id === testId) flyoutRef.current.setId(null);
    }, 120);
  };

  React.useLayoutEffect(() => {
    if (!open) return;
    setBox(trigger.current?.getBoundingClientRect() ?? null);
  }, [open]);
  React.useEffect(() => () => window.clearTimeout(hideTimer.current), []);
  React.useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent): void => {
      if (event.key === "Escape") flyout.setId(null);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, flyout]);

  return (
    <div
      ref={trigger}
      className="flex w-full justify-center"
      onMouseEnter={show}
      onMouseLeave={hideSoon}
      onFocus={show}
    >
      <SidebarMenuButton isActive={active} aria-haspopup="menu" aria-expanded={open} aria-label={label} data-testid={testId}>
        <Glyph icon={icon} active={active} />
        <span className="sr-only">{label}</span>
      </SidebarMenuButton>
      {open &&
        box !== null &&
        createPortal(
          <div
            role="menu"
            aria-label={t("shell.nav.subEntries", { name: label })}
            data-testid={`${testId}-menu`}
            data-slot="dropdown-menu-content"
            className="fixed z-50 max-h-[min(28rem,calc(100vh-2rem))] min-w-[12rem] overflow-y-auto rounded-card border border-line bg-surface p-1 text-[13px] text-ink shadow-pop outline-none"
            style={{ left: box.right + 8, top: Math.max(8, Math.min(box.top, window.innerHeight - 16)) }}
            onMouseEnter={show}
            onMouseLeave={hideSoon}
          >
            <div className="px-2.5 pt-1.5 pb-1 text-[11px] font-semibold tracking-[0.07em] text-muted uppercase">
              {t("shell.nav.subEntries", { name: label })}
            </div>
            {destinations.map((destination) => (
              <button
                key={destination.key}
                type="button"
                role="menuitem"
                className="flex w-full cursor-default items-center gap-2 rounded-control px-2.5 py-1.5 text-left outline-none select-none hover:bg-sunk"
                data-view={destination.view}
                data-href={destination.to}
                onClick={() => {
                  flyout.setId(null);
                  go(destination.to);
                }}
              >
                <Glyph icon={destination.icon} />
                {destination.label}
              </button>
            ))}
          </div>,
          document.body,
        )}
    </div>
  );
}

function TopEntry({ entry, pathname, search, rail, open, onOpenChange }: TopEntryProps) {
  const t = useT();
  const siteLink = useSiteLink();
  const label = t(entry.label);

  if (entry.kind === "fold") {
    const holdsCurrent = containsCurrent(entry, pathname, search);
    if (rail) {
      const destinations = railDestinations(entry, t);
      return (
        <SidebarMenuItem>
          <RailFlyout
            label={label}
            icon={entry.icon}
            active={holdsCurrent}
            destinations={destinations}
            testId={`sidebar-flyout-${entry.key}`}
          />
        </SidebarMenuItem>
      );
    }
    return (
      <SidebarMenuItem>
        <Collapsible open={open} onOpenChange={(next) => onOpenChange(next)}>
          <CollapsibleTrigger render={<SidebarMenuButton className={cn(holdsCurrent && "font-medium")} />}>
            <Glyph icon={entry.icon} />
            <span>{label}</span>
            <span className="ml-auto flex text-muted">
              <Chevron />
            </span>
          </CollapsibleTrigger>
          <CollapsibleContent>
            <SubEntries entries={entry.children} pathname={pathname} search={search} />
          </CollapsibleContent>
        </Collapsible>
      </SidebarMenuItem>
    );
  }

  const childCurrent = containsCurrent(entry, pathname, search);
  const active = isCurrent(entry, pathname, search) && !childCurrent;
  const link = (
    <SidebarMenuButton
      isActive={active}
      tooltip={label}
      aria-label={label}
      render={siteLink(entry.to, { "aria-current": active ? "page" : undefined })}
    >
      <Glyph icon={entry.icon} active={active} />
      <span className="group-data-[collapsible=icon]/sidebar:sr-only">{label}</span>
    </SidebarMenuButton>
  );

  const children = entry.children ?? [];
  if (rail && children.length > 0) {
    return (
      <SidebarMenuItem>
        <RailFlyout
          label={label}
          icon={entry.icon}
          active={active || childCurrent}
          destinations={railDestinations(entry, t)}
          testId={`sidebar-flyout-${entry.key}`}
        />
      </SidebarMenuItem>
    );
  }
  if (children.length === 0 || rail) return <SidebarMenuItem>{link}</SidebarMenuItem>;

  return (
    <SidebarMenuItem>
      <Collapsible open={open} onOpenChange={(next) => onOpenChange(next)}>
        {link}
        <CollapsibleTrigger render={<SidebarMenuAction aria-label={t("shell.nav.subEntries", { name: label })} />}>
          <Chevron />
        </CollapsibleTrigger>
        <CollapsibleContent>
            <SubEntries entries={children} pathname={pathname} search={search} />
        </CollapsibleContent>
      </Collapsible>
    </SidebarMenuItem>
  );
}

function SubEntries({ entries, pathname, search }: { entries: readonly Entry[]; pathname: string; search: string }) {
  const t = useT();
  const link = useSiteLink();
  return (
    <SidebarMenuSub>
      {entries.map((entry) => {
        const label = t(entry.label);
        if (entry.kind === "link") {
          const active = isCurrent(entry, pathname, search);
          return (
            <SidebarMenuSubItem key={entry.key}>
              <SidebarMenuSubButton
                isActive={active}
                render={link(entry.to, { "aria-current": active ? "page" : undefined })}
              >
                <Glyph icon={entry.icon} active={active} />
                <span className="truncate">{label}</span>
              </SidebarMenuSubButton>
            </SidebarMenuSubItem>
          );
        }
        return null;
      })}
    </SidebarMenuSub>
  );
}
