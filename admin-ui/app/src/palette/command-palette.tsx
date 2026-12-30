import * as React from "react";
import { useNavigate } from "react-router-dom";
import { openInNewTab, usePinItems } from "@/components/pin-menu";
import { contextMenu } from "@/lib/context-menu";
import type { MessageKey } from "@/lib/i18n";
import { useLocale, useT } from "@/lib/i18n-react";
import { usePinViews } from "@/components/use-pin-views";
import { Pace } from "@/lib/deployed";
import { useDeployed } from "@/lib/use-deployed";
import { deployedItems } from "./deployed-items";
import { fileTypeIcon } from "@/lib/file-icons";
import { getTheme, subscribeTheme } from "@/lib/theme";
import { Kbd } from "@/components/ui/kbd";
import { appActions } from "./app-actions";
import { callItems } from "./calls";
import { go } from "./go";
import { rank } from "./match";
import { raiseActions } from "./order";
import { hereItems } from "./page-controls";
import { taskItems } from "./tasks";
import { PaletteList } from "./list";
import { remoteItems, remoteNote, textNote } from "./remote-rows";
import type { Note } from "./row";
import { useNotes } from "./notes";
import { textItems } from "./text-items";
import { actionItems, appItems, pageItems, pinItems, type GroupId, type Item } from "./items";
import {
  fileHref,
  issueHref,
  repoHref,
  searchCloudText,
  searchFiles,
  searchGitText,
  searchIssues,
  searchRepos,
  searchWorkbooks,
  useRemote,
} from "./sources";
import { useSiteBase } from "@/lib/site";
import { closePalette } from "./store";
import { PaletteWindow } from "./window";
import { onChatPage, useChatItems } from "./chats";
import { CircleCheck, Code, FileSpreadsheet } from "@keyline-icons/react";

/* The command palette: one box that finds a page, a setting, an app, a file
 * or a note in LosOS Cloud, a conversation in LosOS Chat, a repository in
 * LosOS Repos or one of the pins, and opens it, and that finds what the apps
 * can do and does it.
 * Ctrl/Cmd+Shift+P or Ctrl/Cmd+K opens it from anywhere on the page (Ctrl+K
 * yields to an editor binding it for links; keys.ts), a colon typed outside
 * a text field does too, and so does the search button in the sidebar.
 *
 * The actions: what the open app lists (app-actions.ts) and the buttons of
 * the page on screen (page-controls.ts) come first; what any app can start
 * from anywhere (tasks.ts) and the box's own follow. A query that starts
 * with ">" looks at actions alone.
 *
 * Text inside files is its own group: LosOS Cloud's files through the box's
 * index, LosOS Repos's default branches through `git grep`, cloud first.
 *
 * The popup is window.tsx and what it draws is list.tsx, which the handbook
 * fills with its own pages (handbook/src/search/).
 *
 * Results open where they live: a page here by the router, LosOS Cloud and
 * LosOS Repos by a real navigation (Ctrl/Cmd+Enter or a Ctrl/Cmd-click opens
 * those in a new tab). */

const GROUP_TITLE: Record<GroupId, MessageKey> = {
  here: "palette.group.here",
  pins: "pins.title",
  pages: "palette.group.pages",
  conversations: "palette.group.conversations",
  people: "palette.group.people",
  apps: "palette.group.apps",
  notes: "palette.group.notes",
  files: "palette.group.files",
  workbooks: "palette.group.workbooks",
  repos: "palette.group.repos",
  issues: "palette.group.issues",
  text: "palette.group.text",
  actions: "palette.group.actions",
};

/** How many rows a group shows. The palette is for jumping, not browsing. */
const LIMIT: Record<GroupId, number> = { here: 40, pins: 8, pages: 8, conversations: 8, people: 6, apps: 6, notes: 8, files: 8, workbooks: 6, repos: 6, issues: 6, text: 8, actions: 8 };

/** Letters typed before the box is asked what is inside the files: fewer
 *  match nearly every document. */
const TEXT_MIN = 3;

/** Before anything is typed: the open vault's notes, the pins, where to go, a few repositories,
 *  the open issues given to the person, what to do. */
const IDLE_GROUPS: readonly GroupId[] = ["here", "notes", "conversations", "pins", "pages", "repos", "issues", "actions"];

interface Group {
  id: GroupId;
  items: Item[];
  note: Note;
}

export default function CommandPalette() {
  return <PaletteWindow>{(initial) => <PaletteBody initial={initial} />}</PaletteWindow>;
}

function PaletteBody({ initial }: { initial: string }) {
  const t = useT();
  useLocale();
  React.useSyncExternalStore(subscribeTheme, getTheme, getTheme);
  const navigate = useNavigate();
  const base = useSiteBase();
  const [text, setQuery] = React.useState(initial);
  const onlyActions = text.trimStart().startsWith(">");
  const query = onlyActions ? text.trimStart().slice(1) : text;
  const pinMenu = usePinItems();
  const typed = query.trim().length > 0;

  const notes = useNotes(query, !onlyActions);
  const files = useRemote(!onlyActions, query, 2, searchFiles);
  const workbooks = useRemote(!onlyActions, query, 2, searchWorkbooks);
  const repos = useRemote(!onlyActions, query, 0, searchRepos);
  const issues = useRemote(!onlyActions, query, 0, searchIssues);
  const cloudText = useRemote(!onlyActions, query, TEXT_MIN, searchCloudText);
  const gitText = useRemote(!onlyActions, query, TEXT_MIN, searchGitText);
  // The open app's own actions and the page's buttons, listed first.
  const inApp = appActions();
  const here = hereItems(typed || onlyActions);
  const views = usePinViews();
  const pinned = pinItems(views);
  const deployed = deployedItems(useDeployed(Pace.Page).rows, views.map(({ view }) => view.key));

  const chats = useChatItems();
  const inChat = onChatPage();

  const groups: Group[] = [];
  const push = (id: GroupId, items: Item[], note: Group["note"] = null): void => {
    if (onlyActions ? id === "here" || id === "actions" : typed || IDLE_GROUPS.includes(id)) {
      // Browsing the actions shows them all; a search keeps to the best.
      const shown = items.slice(0, typed || id !== "actions" ? LIMIT[id] : undefined);
      if (shown.length > 0 || note !== null) groups.push({ id, items: shown, note });
    }
  };

  push("here", typed ? rank(here, query) : here);
  const conversations = typed ? rank(chats.conversations, query) : inChat ? chats.conversations : [];
  if (inChat) push("conversations", conversations);
  if (notes.first) push("notes", notes.items, notes.note);
  push("pins", typed ? rank(pinned, query) : pinned);
  // Before anything is typed the pages are a plain list of where to go;
  // the line under each name is for telling matches apart.
  push("pages", typed ? rank(pageItems(), query) : pageItems().map((item) => ({ ...item, detail: null })));
  if (!inChat) push("conversations", conversations);
  push("people", typed ? rank([...chats.people, ...callItems(chats.everyone)], query) : chats.people);
  push("apps", rank([...appItems(), ...deployed], query));
  if (!notes.first) push("notes", notes.items, notes.note);
  push(
    "files",
    remoteItems(files, query, (file) => ({
      id: `file-${file.id}`,
      group: "files",
      title: file.name,
      detail: parentOf(file.path),
      icon: fileTypeIcon(file.name, file.folder),
      target: { kind: "href", href: fileHref(file) },
      pin: { kind: "file", id: file.id, path: file.path, folder: file.folder },
    }), (file) => !notes.lists(file.path)),
    remoteNote(files, {
      busy: "palette.files.looking",
      signIn: "palette.files.signIn",
      notUp: "palette.files.notUp",
      failed: "palette.files.failed",
    }, t),
  );
  push(
    "workbooks",
    remoteItems(workbooks, query, (book) => ({
      id: `workbook-${book.id}`,
      group: "workbooks",
      title: book.name,
      detail: t("sheets.title"),
      icon: FileSpreadsheet,
      target: { kind: "route", to: `/sheets?workbook=${encodeURIComponent(book.id)}` },
    })),
    remoteNote(workbooks, {
      busy: "palette.workbooks.looking",
      failed: "palette.workbooks.failed",
    }, t),
  );
  push(
    "repos",
    remoteItems(repos, query, (repo) => ({
      id: `repo-${repo.owner}-${repo.name}`,
      group: "repos",
      title: `${repo.owner}/${repo.name}`,
      detail: repo.description,
      icon: Code,
      target: { kind: "href", href: repoHref(repo) },
      pin: { kind: "repo", owner: repo.owner, name: repo.name },
    })),
    remoteNote(repos, {
      busy: "palette.repos.looking",
      notUp: "palette.repos.notUp",
      failed: "palette.repos.failed",
    }, t),
  );
  push(
    "issues",
    remoteItems(issues, query, (issue) => ({
      id: `issue-${issue.key}`,
      group: "issues",
      title: issue.title,
      detail: issue.state === "" ? issue.key : `${issue.key} · ${issue.state}`,
      words: issue.key,
      icon: CircleCheck,
      target: { kind: "href", href: issueHref(issue) },
      pin: { kind: "issue", key: issue.key },
    })),
    remoteNote(issues, { busy: "palette.issues.looking", failed: "palette.issues.failed" }, t),
  );
  push("text", textItems(cloudText, gitText, query, t).filter((item) => !notes.lists(item.path)), textNote(cloudText, gitText, t));
  const known = new Set(here.map((item) => item.title));
  const doable = [...taskItems().filter((item) => !known.has(item.title)), ...actionItems()];
  push("actions", typed ? rank(doable, query) : doable);

  const ordered = raiseActions(groups, query.trim());

  const choose = (item: Item, newTab = false): void => {
    closePalette();
    // After the dialog has closed and given the focus back: an action that
    // opens a dialog of its own keeps the focus it takes.
    window.setTimeout(() => go(item.target, newTab, navigate, base), 0);
  };

  // The row's right-click menu: open it here or in a tab, pin it.
  const menu = (item: Item) =>
    contextMenu(() => {
      const target = item.target;
      const newTab = target.kind === "href" ? () => choose(item, true) : target.kind === "route" ? () => openInNewTab(target.to) : undefined;
      return {
        label: item.title,
        sections: [
          [
            { id: "open", label: t("menu.open"), keys: ["Enter"], onSelect: () => choose(item) },
            { ...pinMenu.newTab(() => newTab?.()), keys: ["Mod", "Enter"], hidden: newTab === undefined },
          ],
          [pinMenu.pin(item.pin ?? null, item.group === "issues" ? item.title : undefined)],
        ],
      };
    });

  return (
    <PaletteList
      text={text}
      query={query}
      onText={setQuery}
      label={t("palette.label")}
      placeholder={t("palette.placeholder")}
      groups={ordered.map((group) => ({ ...group, title: (group.id === "here" ? inApp?.name : undefined) ?? t(GROUP_TITLE[group.id]) }))}
      onChoose={choose}
      menu={menu}
      hint={
        <span>
          <Kbd>&gt;</Kbd> {t("palette.hint.actions")}
        </span>
      }
    />
  );
}

/** "/Documents/Taxes/x.pdf" -> "/Documents/Taxes". */
function parentOf(path: string): string {
  const cut = path.replace(/\/+$/, "").lastIndexOf("/");
  return cut <= 0 ? "/" : path.slice(0, cut);
}
