/* What the issues pages add to the search on every page (src/palette/):
 * where to go, a new issue, the layout, and changes to the issue that is
 * open or the ones picked. Finding an issue is the search's own. */

import { useNavigate } from "react-router-dom";
import { useT } from "@/lib/i18n-react";
import { useAppActions, type AppAction } from "@/palette/app-actions";
import { gp } from "../paths";
import type { Home, Layout, Priority } from "./api";
import { PRIORITIES, PRIORITY_NAME } from "./parts";
import { useTracker } from "./store";
import { Bookmark, CirclePlus, CircleUser, Columns3, Flag, Folder, Inbox, Keyboard, List, ListTodo, SlidersHorizontal, UserCheck } from "@keyline-icons/react";

type Menu = "state" | "priority" | "assignee" | "labels";

/** What the list or board on screen can do, beyond the places. */
export interface ListActions {
  layout: Layout;
  /** An issue is open, picked or in focus. */
  chosen: boolean;
  onLayout: (layout: Layout) => void;
  onMenu: (menu: Menu) => void;
  onPriority: (priority: Priority) => void;
  onAssign: (person: string) => void;
  onHelp: () => void;
}

type T = ReturnType<typeof useT>;

function places(home: Home | null, open: (path: string) => () => void, t: T): AppAction[] {
  return [
    { id: "inbox", title: t("tracker.nav.inbox"), icon: Inbox, words: "inbox notifications", run: open("/issues/inbox") },
    { id: "mine", title: t("tracker.nav.mine"), icon: CircleUser, words: "my issues assigned", run: open("/issues") },
    { id: "all", title: t("tracker.nav.all"), icon: ListTodo, words: "all issues", run: open("/issues/all") },
    ...(home?.projects ?? []).map((p) => ({ id: `project-${p.key}`, title: p.name, icon: Folder, words: `${p.key} project ${t("tracker.nav.projects")}`, run: open(`/issues/p/${p.key}`) })),
    ...(home?.views ?? []).map((v) => ({ id: `view-${v.id}`, title: v.name, icon: Bookmark, words: `view ${t("tracker.nav.views")}`, run: open(`/issues/views/${v.id}`) })),
  ];
}

function onList(list: ListActions, me: string | null, t: T): AppAction[] {
  const change = (menu: Menu, key: "tracker.field.state" | "tracker.field.priority" | "tracker.field.assignee" | "tracker.shortcuts.labels", keys: string, words: string): AppAction => ({
    id: `change-${menu}`,
    title: t("tracker.act.menu", { field: t(key) }),
    icon: SlidersHorizontal,
    keys: [keys],
    words,
    hidden: !list.chosen,
    run: () => list.onMenu(menu),
  });
  const other: Layout = list.layout === "board" ? "list" : "board";
  return [
    change("state", "tracker.field.state", "S", "change status move done close"),
    change("priority", "tracker.field.priority", "P", "change priority"),
    change("assignee", "tracker.field.assignee", "A", "change assignee person"),
    change("labels", "tracker.shortcuts.labels", "L", "change labels tags"),
    ...PRIORITIES.map((p) => ({
      id: `priority-${p}`,
      title: t("tracker.act.priority", { name: t(PRIORITY_NAME[p]) }),
      icon: Flag,
      keys: [String(p)],
      words: "set priority",
      hidden: !list.chosen,
      run: () => list.onPriority(p),
    })),
    { id: "mine-now", title: t("tracker.act.mine"), icon: UserCheck, words: "assign to me take", hidden: !list.chosen || me === null, run: () => list.onAssign(me ?? "") },
    { id: "layout", title: t(other === "board" ? "tracker.layout.board" : "tracker.layout.list"), icon: other === "board" ? Columns3 : List, keys: ["B"], words: `layout ${other}`, run: () => list.onLayout(other) },
    { id: "shortcuts", title: t("tracker.shortcuts.title"), icon: Keyboard, keys: ["?"], words: "keyboard shortcuts keys help", run: list.onHelp },
  ];
}

export function useTrackerActions(onCreate: () => void, list?: ListActions): void {
  const t = useT();
  const navigate = useNavigate();
  const { home } = useTracker();
  const open = (path: string) => () => void navigate(gp(path));
  useAppActions(t("git.nav.issues"), [
    { id: "new-issue", title: t("tracker.new"), icon: CirclePlus, keys: ["C"], words: "new issue create add ticket", hidden: home !== null && home.projects.length === 0, run: onCreate },
    ...(list === undefined ? [] : onList(list, home?.me ?? null, t)),
    ...places(home, open, t),
  ]);
}
