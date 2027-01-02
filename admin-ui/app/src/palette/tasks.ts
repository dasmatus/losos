/* What each app can start, from any page. Picking one goes to its page and
 * presses the button there (handoff.ts), so it does what that button does.
 * A new one takes an entry here and `data-task="<id>"` on the control, or an
 * action of the same id given to `useAppActions`. */

import { canUse, sharedApp } from "@/lib/api";
import { recallAvailability } from "@/lib/apps";
import type { MessageKey } from "@/lib/i18n";
import { t, template } from "@/lib/i18n";
import type { IconComponent } from "@/lib/icon";
import { canMakeIssue, composeMailHref, newIssueHref } from "@/lib/intents";
import { onlyShowIn, type Tag } from "@/lib/only-show-in";
import { paneHref } from "@/lib/routes";
import { paneOpen, type SettingsPaneId } from "@/screens/settings/panes";
import {
  Archive,
  CalendarPlus,
  ChartColumn,
  CirclePlus,
  Code,
  FilePlus,
  FileSpreadsheet,
  FolderPlus,
  Grid2x2,
  HardDrive,
  KeyRound,
  LibraryBig,
  Link,
  Message,
  MessageSquare,
  Pen,
  Play,
  Puzzle,
  StickyNotePlus,
  UserPlus,
  Workflow,
} from "@keyline-icons/react";
import type { Item, Target } from "./items";

export interface Task {
  id: string;
  /** What it is called, and the name of where it happens. */
  title: MessageKey;
  place: MessageKey;
  icon: IconComponent;
  /** Other words it is found by, in English. */
  words: string;
  /** Where it happens. */
  path: string;
  /** The address starts it by itself: nothing to press on arrival. */
  direct?: boolean;
  /** Its control there, where that is not marked `data-task`. */
  control?: string;
  shown: () => boolean;
  /** The first release that offers it (lib/only-show-in.ts). */
  onlyShowIn?: Tag;
}

const files = (): boolean => sharedApp("cloud");
const repos = (): boolean => canMakeIssue() && recallAvailability().code !== "absent";

function pane(id: SettingsPaneId): Pick<Task, "place" | "path" | "shown"> {
  return { place: `settings.panes.${id}.label`, path: paneHref(id), shown: () => paneOpen(id) };
}

const tasks: readonly Task[] = [
  { id: "new-document", title: "office.md.newDoc", place: "shell.nav.cloud", icon: FilePlus, words: "create write paper office word text", path: "/cloud/files", shown: files },
  { id: "new-presentation", title: "office.md.newDeck", place: "shell.nav.cloud", icon: ChartColumn, words: "create slides deck office powerpoint", path: "/cloud/files", shown: files },
  { id: "new-workbook", title: "sheets.new", place: "shell.nav.cloud", icon: FileSpreadsheet, words: "create spreadsheet sheet table office excel", path: "/cloud/files", shown: files },
  { id: "new-folder", title: "cloud.folder.new", place: "shell.nav.cloud", icon: FolderPlus, words: "create directory files", path: "/cloud/files", shown: files },
  { id: "new-note", title: "notes.new", place: "notes.title", icon: StickyNotePlus, words: "create write markdown obsidian vault", path: "/cloud/notes", control: "[data-new-note]", shown: files },
  { id: "write-mail", title: "palette.task.mail", place: "shell.nav.mail", icon: Pen, words: "new compose message email send", path: composeMailHref({}), direct: true, shown: () => sharedApp("mail") },
  { id: "new-chat", title: "chat.list.newChat", place: "shell.nav.chat", icon: Message, words: "new write chat direct dm person talk", path: "/chat/", shown: () => sharedApp("chat") },
  { id: "new-room", title: "chat.list.newRoom", place: "shell.nav.chat", icon: MessageSquare, words: "create chat group channel matrix", path: "/chat/", shown: () => sharedApp("chat") },
  { id: "new-event", title: "calendar.new", place: "shell.nav.calendar", icon: CalendarPlus, words: "create add meeting appointment", path: "/calendar", shown: () => sharedApp("calendar") },
  { id: "subscribe-calendar", title: "palette.task.subscribe", place: "shell.nav.calendar", icon: Link, words: "add ics webcal holidays feed", path: "/calendar", shown: () => sharedApp("calendar") },
  { id: "new-contact", title: "contacts.new", place: "shell.nav.contacts", icon: UserPlus, words: "create add person address phone", path: "/contacts", shown: () => sharedApp("contacts") },
  { id: "new-issue", title: "tracker.new", place: "shell.nav.git", icon: CirclePlus, words: "create add ticket bug task", path: newIssueHref({}), direct: true, shown: repos },
  { id: "new-board", title: "tracker.board.new", place: "shell.nav.git", icon: Grid2x2, words: "create add kanban project tracker", path: "/repos/issues/new-project?board", direct: true, shown: repos },
  { id: "new-repository", title: "git.repos.new", place: "shell.nav.git", icon: Code, words: "create repo git project", path: "/repos", shown: repos },
  { id: "new-diagram", title: "dg.file.new", place: "shell.nav.lab", icon: Workflow, words: "create draw canvas whiteboard flowchart", path: "/diagrams", shown: () => canUse("lab") },
  { id: "new-space", title: "palette.task.space", place: "shell.nav.wiki", icon: LibraryBig, words: "create new wiki knowledge base", path: "/wikis", shown: repos },
  { id: "run-workflow", title: "ci.dispatch.title", place: "shell.nav.ci", icon: Play, words: "start build ci actions job", path: "/ci", shown: () => sharedApp("ci") },
  { id: "new-app", title: "userApps.editor.newTitle", place: "shell.nav.apps", icon: Puzzle, words: "new create build ai program", direct: true, path: "/apps/new", shown: () => paneOpen("apps") },
  { id: "new-compose-app", title: "compose.newTitle", place: "shell.nav.apps", icon: Puzzle, words: "create install docker container yaml stack self-host", direct: true, path: "/apps/compose", shown: () => paneOpen("apps") },
  { id: "write-widget", title: "palette.task.widget", icon: Puzzle, words: "new create html look", ...pane("look") },
  { id: "add-disk", title: "palette.task.disk", icon: HardDrive, words: "new drive storage grow space", ...pane("storage") },
  { id: "back-up", title: "panes.backup.runs.now", icon: Archive, words: "backup save copy restic run start", ...pane("backup") },
  { id: "add-person", title: "users.form.title", icon: UserPlus, words: "new user account create member", ...pane("users") },
  { id: "new-token", title: "palette.task.token", icon: KeyRound, words: "create key api personal access", ...pane("access") },
];

export function taskById(id: string): Task | undefined {
  return tasks.find((task) => task.id === id);
}

/** Where a task's control is on its page. */
export function taskControl(task: Task): string {
  return task.control ?? `[data-task="${task.id}"]`;
}

/** What a page's control starts, when it is one of the tasks. */
export function taskOf(control: Element): Task | undefined {
  return tasks.find((task) => control.matches(taskControl(task)));
}

export function taskWords(task: Task): string {
  return `${template(task.title, undefined, "en")} ${template(task.place, undefined, "en")} ${task.words}`;
}

function targetOf(task: Task): Target {
  if (task.direct !== true) return { kind: "task", id: task.id, path: task.path };
  return { kind: "route", to: task.path };
}

/** The tasks this person can start, as rows of the palette. */
export function taskItems(): Item[] {
  return tasks
    .filter((task) => onlyShowIn(task.onlyShowIn) && task.shown())
    .map((task) => ({
      id: `task-${task.id}`,
      group: "actions" as const,
      title: t(task.title),
      location: t(task.place),
      icon: task.icon,
      words: taskWords(task),
      target: targetOf(task),
    }));
}
