/* Every screen of the shell, each in a chunk of its own, and how to have one
 * ready before it is asked for.
 *
 * A screen is never drawn half-made. The router moves in a React transition,
 * so the page a person is on stays, and works, until the next one has its
 * code and its first answers (src/kept/). What makes that quick is starting
 * early: the code of the everyday screens comes while the browser is idle,
 * and a screen's answers are asked for when a pointer rests on its link, or
 * the moment it is pressed. */
import * as React from "react";
import { whenIdle } from "./defer";

/** A screen's module may name what it reads before it can draw. */
interface ScreenModule {
  readAhead?: (path: string) => void;
  [other: string]: unknown;
}

type Import<M> = () => Promise<M>;

const wizard = () => import("@/screens/Wizard");
const home = () => import("@/screens/Home");
const board = () => import("@/widgets/board");
const settings = () => import("@/screens/Settings");
const office = () => import("@/screens/Office");
const sheets = () => import("@/screens/Sheets");
const ownApps = () => import("@/apps/screens");
const compose = () => import("@/apps/compose/screen");
const mail = () => import("@/mail/app");
const wikis = () => import("@/wikis/app");
const contacts = () => import("@/contacts/app");
const person = () => import("@/people/page/screen");
const calendar = () => import("@/calendar/app");
const chat = () => import("@/chat/app");
const ci = () => import("@/ci/app");
const repos = () => import("@/repos/app");
const cloud = () => import("@/cloud/app");
const diagrams = () => import("@/lab/app");

export const Wizard = React.lazy(wizard);
export const Home = React.lazy(home);
export const WidgetBoard = React.lazy(() => board().then((m) => ({ default: m.WidgetBoard })));
export const Settings = React.lazy(settings);
/* Documents (losos.office.folder) and the editor, on boxes that edit a
 * folder of documents. */
export const Office = React.lazy(office);
export const Sheets = React.lazy(sheets);
export const AppScreen = React.lazy(() => ownApps().then((m) => ({ default: m.AppScreen })));
export const AppEditorScreen = React.lazy(() => ownApps().then((m) => ({ default: m.AppEditorScreen })));
export const ComposeScreen = React.lazy(() => compose().then((m) => ({ default: m.ComposeScreen })));
export const Mail = React.lazy(mail);
export const Wikis = React.lazy(wikis);
export const Contacts = React.lazy(contacts);
export const Person = React.lazy(person);
export const Calendar = React.lazy(calendar);
/* The only screen that brings matrix-js-sdk and its crypto. */
export const Chat = React.lazy(chat);
export const Ci = React.lazy(ci);
/* Public repositories read without an account; the screen keeps its own
 * auth against /repos/api/graphql. */
export const Git = React.lazy(() => repos().then((m) => ({ default: m.GitApp })));
export const Cloud = React.lazy(cloud);
/* LosOS Diagrams, with its Rust core. */
export const Diagrams = React.lazy(diagrams);

/* Shown over a screen rather than as one, so fetched when they open. */
export const PageEditorDock = React.lazy(() => import("@/pages/editor").then((m) => ({ default: m.PageEditorDock })));
export const Tour = React.lazy(() => import("@/tour/tour"));
/* The calendar's reminders, which the shell holds on every screen. */
export const Reminders = React.lazy(() => import("@/calendar/reminders"));
/* Another box asks who the person is, for its LosOS Repos. */
export const ChatVouch = React.lazy(() => import("@/chat/vouch"));
/* The edge gateway asks who one of its administrators is. */
export const GatewayApproval = React.lazy(() => import("@/screens/gateway-approval"));
/* The television (src/tv/): only a set, or a desk that asked for one. */
export const TvView = React.lazy(() => import("@/tv/view"));

/* The first that matches a path is its screen. */
const byPath: readonly [RegExp, Import<ScreenModule>][] = [
  [/^\/(\?|$)/, home],
  [/^\/apps\/compose(\?|$)/, compose],
  [/^\/apps\/./, ownApps],
  [/^\/(storage|mesh|machines|apps|settings)(\/|\?|$)/, settings],
  [/^\/office(\/|\?|$)/, office],
  [/^\/sheets(\?|$)/, sheets],
  [/^\/mail(\?|$)/, mail],
  [/^\/contacts(\?|$)/, contacts],
  [/^\/people\//, person],
  [/^\/calendar(\?|$)/, calendar],
  [/^\/chat(\/|\?|$)/, chat],
  [/^\/ci(\/|\?|$)/, ci],
  [/^\/repos(\/|\?|$)/, repos],
  [/^\/cloud(\/|\?|$)/, cloud],
  [/^\/diagrams(\/|\?|$)/, diagrams],
  [/^\/wikis(\/|\?|$)/, wikis],
];

/** Fetch the code of the screen at `path`. */
export async function fetchScreen(path: string): Promise<ScreenModule | null> {
  const screen = byPath.find(([at]) => at.test(path))?.[1];
  // A chunk that cannot be fetched now is fetched, and explained, on the visit.
  // One that fails while it runs is only explained here: WebKit hands the
  // visit the same half-run code and says nothing.
  return screen === undefined ? null : screen().catch((error: unknown) => (console.error("%s", path, error), null));
}

/** Have the screen at `path` ready: its code, then its first answers. */
export async function prepareScreen(path: string): Promise<void> {
  (await fetchScreen(path))?.readAhead?.(path);
}

/** Fetch the everyday screens' code, one at a time, while nobody waits.
 *  Chat and Diagrams are heavy, so theirs waits for a sign of interest. */
export function fetchScreensWhenIdle(shared: readonly string[]): () => void {
  const wanted: Import<unknown>[] = [home, board, settings, repos];
  const byApp: [string, Import<unknown>][] = [["cloud", cloud], ["mail", mail], ["contacts", contacts], ["calendar", calendar], ["ci", ci]];
  for (const [app, screen] of byApp) if (shared.includes(app)) wanted.push(screen);
  let cancel = () => {};
  const next = () => {
    const screen = wanted.shift();
    if (screen !== undefined) cancel = whenIdle(() => void screen().then(next, () => {}));
  };
  next();
  return () => {
    wanted.length = 0;
    cancel();
  };
}
