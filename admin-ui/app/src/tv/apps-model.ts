/* Pure reductions for the television's app screens. No React, no fetch, and
 * no calls into the desk's API clients: an array goes in, an array that fits
 * one screen comes out. Nothing here sorts an array it was given, which is
 * what makes the ordering tests worth running.
 *
 * Every screen is capped to a screenful because .tv-root is overflow:hidden
 * and focusItem focuses with preventScroll: a focused row the cap pushed off
 * the bottom of the screen would be a ring the viewer cannot see. The
 * "showing X of Y" line says what was left out without offering paging in
 * this iteration. */

import type { MessageKey } from "@/lib/i18n";

export const FILE_LIMIT = 8;
export const PHOTO_LIMIT = 12;
export const PHOTO_GROUPS = 3;
export const REPO_LIMIT = 8;
export const ISSUES_PER_COLUMN = 4;
export const STATE_COLUMNS = 6;

// ── Files ─────────────────────────────────────────────────────────────────

export interface TvFileEntry {
  readonly id: number;
  readonly name: string;
  readonly path: string;
  readonly dir: boolean;
  readonly size: number;
  readonly mtime: number;
}

const byText = (a: string, b: string): number => (a < b ? -1 : a > b ? 1 : 0);

/** Directories first, then names, then paths: the same order every time. */
export function fileRows(entries: readonly TvFileEntry[], limit = FILE_LIMIT): readonly TvFileEntry[] {
  return [...entries]
    .sort(
      (a, b) =>
        Number(b.dir) - Number(a.dir) || byText(a.name, b.name) || byText(a.path, b.path) || a.id - b.id,
    )
    .slice(0, Math.max(0, limit));
}

// ── Photos ────────────────────────────────────────────────────────────────

export interface TvPhotoEntry {
  readonly id: number;
  readonly name: string;
  readonly taken?: string | undefined;
  readonly mtime: number;
  readonly etag: string;
}

export interface TvPhotoGroup {
  readonly id: string;
  readonly label: string;
  readonly photos: readonly TvPhotoEntry[];
}

function photoMonth(photo: TvPhotoEntry): string {
  if (typeof photo.taken === "string" && /^\d{4}-\d{2}/.test(photo.taken)) return photo.taken.slice(0, 7);
  const when = new Date(photo.mtime * 1000);
  return Number.isNaN(when.getTime()) ? "unknown" : when.toISOString().slice(0, 7);
}

/** Newest month first, newest photo first inside a month. The unbounded photo
 *  index is cut twice: a cap on pictures, and a cap on how many month groups
 *  can fit a screen. */
export function photoGroups(
  photos: readonly TvPhotoEntry[],
  limit = PHOTO_LIMIT,
  groups = PHOTO_GROUPS,
): readonly TvPhotoGroup[] {
  const sorted = [...photos].sort(
    (a, b) => byText(photoMonth(b), photoMonth(a)) || byText(b.taken ?? "", a.taken ?? "") || b.mtime - a.mtime || a.id - b.id,
  );
  const collected = new Map<string, TvPhotoEntry[]>();
  let shown = 0;
  for (const photo of sorted) {
    if (shown >= limit) break;
    const month = photoMonth(photo);
    const bucket = collected.get(month) ?? [];
    bucket.push(photo);
    collected.set(month, bucket);
    shown += 1;
  }
  return [...collected.entries()]
    .slice(0, Math.max(0, groups))
    .map(([month, bucket]) => ({ id: month, label: month, photos: bucket }));
}

// ── Code ──────────────────────────────────────────────────────────────────

export interface TvRepo {
  readonly id: number;
  readonly full_name: string;
  readonly description: string;
  readonly private: boolean;
  readonly updated: string;
  readonly default_branch: string;
}

/** Most recently touched first, with the full name as a stable tie-break. */
export function repoRows(repos: readonly TvRepo[], limit = REPO_LIMIT): readonly TvRepo[] {
  return [...repos]
    .sort((a, b) => byText(b.updated, a.updated) || byText(a.full_name, b.full_name) || a.id - b.id)
    .slice(0, Math.max(0, limit));
}

// ── Issues ────────────────────────────────────────────────────────────────

export type TvCategory = "backlog" | "unstarted" | "started" | "done" | "canceled";
export type TvPriority = 0 | 1 | 2 | 3 | 4;

/** CATEGORY_ORDER in src/repos/tracker/api.ts. The fallback has no state list
 *  from /tracker, so the five categories are the columns. */
export const CATEGORY_ORDER: readonly TvCategory[] = ["backlog", "unstarted", "started", "done", "canceled"];

function closed(category: TvCategory): boolean {
  return category === "done" || category === "canceled";
}

export interface TvIssueState {
  readonly id: number;
  readonly name: string;
  readonly category: TvCategory;
  readonly position: number;
}

export interface TvIssueEntry {
  readonly key: string;
  readonly title: string;
  readonly state: TvIssueState;
  readonly priority: TvPriority;
  readonly assignee: string | null;
  readonly labels: readonly { readonly name: string }[];
  readonly sort: number;
}

export interface TvIssueCard {
  readonly id: string;
  readonly key: string;
  readonly title: string;
  /** A full name where /tracker supplied one, else the login, else null. */
  readonly assignee: string | null;
  readonly priority: TvPriority;
  readonly labels: readonly string[];
}

export interface TvIssueColumn {
  readonly id: string;
  /** Empty for a workflow state, whose name comes from the server. */
  readonly name: string;
  /** Set for the category fallback; the view translates it with the existing
   *  pure CATEGORY_NAME map. A real workflow state keeps its server name. */
  readonly category: TvCategory | null;
  readonly fallback: boolean;
  readonly closed: boolean;
  readonly cards: readonly TvIssueCard[];
}

/** Login as written, full name when /tracker gave one, null when nobody is
 *  assigned. The view supplies tracker.unassigned for the last case. */
export function issueCard(
  issue: TvIssueEntry,
  people: readonly { readonly login: string; readonly fullName: string }[] = [],
): TvIssueCard {
  let assignee: string | null = null;
  if (issue.assignee !== null && issue.assignee !== "") {
    assignee = issue.assignee;
    const person = people.find((p) => p.login === issue.assignee);
    if (person !== undefined && person.fullName.trim() !== "") assignee = person.fullName;
  }
  return {
    id: issue.key,
    key: issue.key,
    title: issue.title,
    assignee,
    priority: issue.priority,
    labels: issue.labels.map((label) => label.name),
  };
}

function cardsFor(
  issues: readonly TvIssueEntry[],
  people: readonly { readonly login: string; readonly fullName: string }[],
  matches: (issue: TvIssueEntry) => boolean,
  perColumn: number,
): readonly TvIssueCard[] {
  return issues
    .filter(matches)
    .sort((a, b) => a.sort - b.sort || byText(a.key, b.key))
    .slice(0, Math.max(0, perColumn))
    .map((issue) => issueCard(issue, people));
}

/** A Jira-style board: one column per workflow state when /tracker gave
 *  states, otherwise one per category. Done and canceled stay on the board,
 *  dimmed: closing a row must not make it vanish from a read-only view. */
export function issueColumns(
  states: readonly TvIssueState[],
  issues: readonly TvIssueEntry[],
  options: {
    readonly perColumn?: number;
    readonly columns?: number;
    readonly people?: readonly { readonly login: string; readonly fullName: string }[];
  } = {},
): readonly TvIssueColumn[] {
  const perColumn = options.perColumn ?? ISSUES_PER_COLUMN;
  const maxColumns = options.columns ?? STATE_COLUMNS;
  const people = options.people ?? [];

  if (states.length > 0) {
    const unique = new Map<number, TvIssueState>();
    for (const state of states) if (!unique.has(state.id)) unique.set(state.id, state);
    return [...unique.values()]
      .sort((a, b) => a.position - b.position || a.id - b.id)
      .slice(0, Math.max(0, maxColumns))
      .map((state) => ({
        id: `state-${String(state.id)}`,
        name: state.name,
        category: state.category,
        fallback: false,
        closed: closed(state.category),
        cards: cardsFor(
          issues,
          people,
          (issue) => issue.state.id === state.id,
          perColumn,
        ),
      }));
  }

  return CATEGORY_ORDER.map((category) => ({
    id: category,
    name: "",
    category,
    fallback: true,
    closed: closed(category),
    cards: cardsFor(
      issues,
      people,
      (issue) => issue.state.category === category,
      perColumn,
    ),
  }));
}

// ── Settings ──────────────────────────────────────────────────────────────

export type TvSettingValue =
  | { readonly kind: "text"; readonly text: string }
  | { readonly kind: "message"; readonly key: MessageKey };

export interface TvSettingRow {
  readonly id: string;
  readonly label: MessageKey;
  readonly value: TvSettingValue;
}

export interface TvSettings {
  readonly hostName: string;
  readonly sharingMyStorage: boolean;
  readonly sharingLocally: boolean;
  readonly gpuEnable: boolean;
  readonly proxyEnable: boolean;
  readonly clusterEnable: boolean;
  readonly shareCompute: boolean;
  readonly computeWindowStart: string;
  readonly computeWindowEnd: string;
  readonly hardeningApparmor: boolean;
  readonly hardeningMalloc: boolean;
  readonly hardeningNosmt: boolean;
  readonly hardeningUsbguard: boolean;
}

const flag = (on: boolean): TvSettingValue =>
  on ? { kind: "message", key: "tv.on" } : { kind: "message", key: "tv.off" };

/** A curated summary, not the JSON: the host, what it shares, the compute
 *  window and the four hardening flags. Everything is read-only here. */
export function settingRows(settings: TvSettings): readonly TvSettingRow[] {
  const rows: TvSettingRow[] = [
    {
      id: "host",
      label: "tv.settings.host",
      value: { kind: "text", text: settings.hostName || "" },
    },
    { id: "sharing", label: "tv.settings.sharing", value: flag(settings.sharingMyStorage) },
    { id: "local", label: "tv.settings.local", value: flag(settings.sharingLocally) },
    { id: "proxy", label: "tv.settings.proxy", value: flag(settings.proxyEnable) },
    { id: "cluster", label: "tv.settings.cluster", value: flag(settings.clusterEnable) },
    { id: "compute", label: "tv.settings.compute", value: flag(settings.shareCompute) },
    {
      id: "window",
      label: "tv.settings.window",
      value:
        settings.computeWindowStart !== "" && settings.computeWindowEnd !== ""
          ? { kind: "text", text: `${settings.computeWindowStart}–${settings.computeWindowEnd}` }
          : { kind: "message", key: "tv.settings.notSet" },
    },
    {
      id: "apparmor",
      label: "tv.settings.apparmor",
      value: flag(settings.hardeningApparmor),
    },
    { id: "malloc", label: "tv.settings.malloc", value: flag(settings.hardeningMalloc) },
    { id: "nosmt", label: "tv.settings.nosmt", value: flag(settings.hardeningNosmt) },
    { id: "usbguard", label: "tv.settings.usbguard", value: flag(settings.hardeningUsbguard) },
  ];
  return rows;
}
