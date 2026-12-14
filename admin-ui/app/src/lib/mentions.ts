import * as React from "react";
import { getProfiles, searchAll, type Profile, type TagSearchHit } from "@/lib/api";

/* @ tags: a person on this box, a file in the signed-in person's LosOS
 * Cloud, an issue of LosOS Repos's tracker, or anything else the unified
 * search can find, picked by typing @ and written into the text as
 * Markdown (or a Matrix ID in LosOS Chat) that any other reader still
 * makes sense of:
 *
 *   a person   @eva                                  (their sign-in name)
 *   a Matrix ID @tag-chief-of-staff:mattbox.local    (LosOS Chat)
 *   a file     [@plan.canvas](/diagrams?file=...)    (a link on this box)
 *   an issue   [LOS-12 Fix the header](/repos/issues/LOS-12)
 *
 * People come from GET /api/profiles, files from the Cloud service's own
 * search (GET /cloud/api/files/search), issues from LosOS Repos's
 * (GET /git/api/v1/tracker/issues), and the rest from GET /api/search.
 * Any source failing leaves the others. A composer that has room members
 * (LosOS Chat) feeds them in as extras so people and bots sit first. */

export type MentionKind = "person" | "file" | "issue" | "git" | "mail" | "chat";

export type Mention =
  | { kind: "person"; id: string; label: string; detail: string; person: Profile; matrixId?: string }
  | { kind: "file"; id: string; label: string; detail: string; href: string; dir: boolean; source?: string }
  | { kind: "issue"; id: string; label: string; detail: string; href: string; key: string }
  | { kind: "git" | "mail" | "chat"; id: string; label: string; detail: string; href: string; source?: string };

export type MentionSegment =
  | { kind: "text"; text: string }
  | { kind: "chip"; raw: string; mention: Mention };

interface CloudEntry {
  id: number;
  path: string;
  name: string;
  dir: boolean;
}

let people: Promise<Profile[]> | null = null;

/** Everyone on this box with a profile, fetched once per page. */
export function loadPeople(): Promise<Profile[]> {
  people ??= getProfiles().then(
    (r) => (Array.isArray(r.people) ? r.people : []),
    () => {
      people = null;
      return [];
    },
  );
  return people;
}

/** The box's people by sign-in name, once they have loaded. */
export function usePeople(): ReadonlyMap<string, Profile> {
  const [byName, setByName] = React.useState<ReadonlyMap<string, Profile>>(new Map());
  React.useEffect(() => {
    let live = true;
    void loadPeople().then((list) => {
      if (live) setByName(new Map(list.map((p) => [p.name, p])));
    });
    return () => {
      live = false;
    };
  }, []);
  return byName;
}

/** Where a file mention goes: a diagram opens in Diagrams, anything else in
 * its folder in LosOS Cloud with the file marked. */
export function fileHref(entry: CloudEntry): string {
  if (!entry.dir && /\.canvas$/i.test(entry.name)) return `/diagrams?file=${encodeURIComponent(entry.path).replace(/[()]/g, (c) => (c === "(" ? "%28" : "%29"))}`;
  return `/cloud/files?fileid=${entry.id}`;
}

/** A link a file or issue mention may carry: only these apps on this origin. */
export function isMentionHref(href: string): boolean {
  if (!href.startsWith("/") || href.startsWith("//")) return false;
  return /^(?:\/cloud\/files|\/diagrams|\/git(?:\/|$)|\/mail(?:\/|$)|\/chat(?:\/|$))/.test(href);
}

async function searchIssues(q: string, signal: AbortSignal): Promise<Mention[]> {
  if (q.trim() === "") return [];
  const res = await fetch(`/repos/api/v1/tracker/issues?${new URLSearchParams({ q, limit: "5", sort: "updated" }).toString()}`, {
    credentials: "same-origin",
    signal,
  });
  if (!res.ok) return [];
  const body = (await res.json()) as { issues?: unknown };
  return (Array.isArray(body.issues) ? (body.issues as { key: unknown; title: unknown }[]) : [])
    .filter((i): i is { key: string; title: string } => typeof i.key === "string" && /^[A-Z][A-Z0-9]{1,5}-\d+$/.test(i.key) && typeof i.title === "string")
    .slice(0, 5)
    .map((i) => ({ kind: "issue", id: `issue:${i.key}`, label: i.title, detail: i.key, key: i.key, href: `/repos/issues/${i.key}` }));
}

async function searchFiles(q: string, signal: AbortSignal): Promise<Mention[]> {
  if (q.trim() === "") return [];
  const res = await fetch(`/cloud/api/files/search?q=${encodeURIComponent(q)}&limit=6`, {
    credentials: "same-origin",
    signal,
  });
  if (!res.ok) return [];
  const body = (await res.json()) as { entries?: unknown };
  return (Array.isArray(body.entries) ? (body.entries as CloudEntry[]) : []).slice(0, 6).map((e) => ({
    kind: "file" as const,
    id: `file:${e.id}`,
    label: e.name,
    detail: e.path.includes("/") ? e.path.slice(0, e.path.lastIndexOf("/")) : "",
    href: fileHref(e),
    dir: e.dir,
    source: "cloud",
  }));
}

function basename(path: string): string {
  const trimmed = path.replace(/\/+$/, "");
  const cut = Math.max(trimmed.lastIndexOf("/"), trimmed.lastIndexOf(":"));
  return trimmed.slice(cut + 1) || trimmed;
}

function looksLikeFile(path: string): boolean {
  return /\.[A-Za-z0-9]{1,8}$/.test(basename(path));
}

function cloudPathHref(path: string): string {
  const cut = path.lastIndexOf("/");
  if (cut < 0) return "/cloud/files";
  const folder = path
    .slice(0, cut)
    .split("/")
    .filter((part) => part.length > 0)
    .map(encodeURIComponent)
    .join("/");
  return folder === "" ? "/cloud/files" : `/cloud/files/${folder}`;
}

function gitHitHref(path: string): string {
  const cut = path.indexOf(":");
  const repo = cut < 0 ? path : path.slice(0, cut);
  const [owner, name] = repo.split("/");
  if (owner === undefined || owner === "" || name === undefined || name === "") return "/repos";
  return `/repos/${encodeURIComponent(owner)}/${encodeURIComponent(name)}`;
}

function hitHref(hit: TagSearchHit): string {
  switch (hit.source) {
    case "cloud":
      return cloudPathHref(hit.path);
    case "git":
      return gitHitHref(hit.path);
    case "mail":
      return "/mail";
    case "chat":
      return "/chat/";
    default:
      return "/";
  }
}

/** One unified-search hit as a mention the picker can insert. */
export function hitToMention(hit: TagSearchHit): Mention {
  const name = basename(hit.path);
  const snippet = hit.snippet.filter((s) => s.trim() !== "").join("").slice(0, 80);
  const href = hitHref(hit);
  if (hit.source === "cloud" || (looksLikeFile(hit.path) && (hit.source === "chat" || hit.source === "git"))) {
    return {
      kind: "file",
      id: `hit:${hit.source}:${hit.path}`,
      label: name,
      detail: snippet,
      source: hit.source,
      href,
      dir: false,
    };
  }
  if (hit.source === "git") {
    return { kind: "git", id: `hit:git:${hit.path}`, label: name, detail: hit.path, href, source: "git" };
  }
  if (hit.source === "mail") {
    return { kind: "mail", id: `hit:mail:${hit.path}`, label: hit.path, detail: snippet, href: "/mail", source: "mail" };
  }
  return { kind: "chat", id: `hit:chat:${hit.path}`, label: hit.path || name, detail: snippet, href: "/chat/", source: "chat" };
}

async function searchUnified(q: string, signal: AbortSignal): Promise<Mention[]> {
  if (q.trim() === "") return [];
  const { hits } = await searchAll(q, { signal });
  return (Array.isArray(hits) ? hits : []).map(hitToMention);
}

/** People whose sign-in or display name has `q` in it, then files, issues
 *  and the other unified-search groups. */
export async function searchMentions(q: string, signal: AbortSignal): Promise<Mention[]> {
  const needle = q.toLocaleLowerCase();
  const quiet = (err: unknown): Mention[] => {
    if (signal.aborted) throw err;
    return [];
  };
  const [list, files, issues, unified] = await Promise.all([
    loadPeople(),
    searchFiles(q, signal).catch(quiet),
    searchIssues(q, signal).catch(quiet),
    q.trim() === "" ? Promise.resolve([]) : searchUnified(q, signal).catch(quiet),
  ]);
  const found: Mention[] = list
    .filter((p) => p.name.includes(needle) || p.displayName.toLocaleLowerCase().includes(needle))
    .sort((a, b) => Number(!a.name.startsWith(needle)) - Number(!b.name.startsWith(needle)))
    .slice(0, 5)
    .map((p) => ({ kind: "person", id: `person:${p.name}`, label: p.displayName.trim() || p.name, detail: `@${p.name}`, person: p }));
  return mergeMentions(found, [...files, ...issues, ...unified]);
}

/** Extra mentions (room members) first, then the search hits, without
 *  repeating the same person or the same file name. */
export function mergeMentions(extra: readonly Mention[], found: readonly Mention[]): Mention[] {
  const ids = new Set(extra.map((m) => m.id));
  const people = new Set(extra.filter((m) => m.kind === "person").map((m) => m.person.name));
  const files = new Set(extra.filter((m) => m.kind === "file").map((m) => m.label.toLocaleLowerCase()));
  const rest = found.filter((m) => {
    if (ids.has(m.id)) return false;
    if (m.kind === "person" && people.has(m.person.name)) return false;
    if (m.kind === "file" && files.has(m.label.toLocaleLowerCase())) return false;
    return true;
  });
  return [...extra, ...rest];
}

/** Keep the mentions whose name, detail or sign-in name holds `q`. */
export function filterMentions(list: readonly Mention[], q: string): Mention[] {
  const needle = q.toLocaleLowerCase();
  if (needle === "") return [...list];
  return list.filter((m) => {
    if (m.label.toLocaleLowerCase().includes(needle)) return true;
    if (m.detail.toLocaleLowerCase().includes(needle)) return true;
    if (m.kind === "person") {
      if (m.person.name.includes(needle)) return true;
      if (m.matrixId !== undefined && m.matrixId.toLocaleLowerCase().includes(needle)) return true;
    }
    return false;
  });
}

/** The Markdown a picked mention becomes. People in Chat carry a Matrix ID. */
export function mentionText(m: Mention): string {
  if (m.kind === "person") return m.matrixId ?? `@${m.person.name}`;
  if (m.kind === "issue") return `[${m.key} ${m.label.replace(/[[\]\n]/g, "")}](${m.href})`;
  return `[@${m.label.replace(/[[\]\n]/g, "")}](${m.href})`;
}

/** The @ query being typed just before the caret, if any. */
export function queryAt(text: string, caret: number): { start: number; q: string } | null {
  const m = /(^|[\s([{])@([^\s@[\]()]{0,40})$/.exec(text.slice(0, caret));
  if (m === null) return null;
  return { start: caret - m[2]!.length - 1, q: m[2]! };
}

const MXID = /@[a-z0-9._=/+-]+:[a-z0-9.-]+(?::\d+)?/g;

/** Every distinct Matrix ID in the text, in the order they appear. */
export function extractMxids(text: string): string[] {
  return [...new Set(text.match(MXID) ?? [])];
}

function escapeHtml(s: string): string {
  return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
}

const BODY_TOKEN = /\[([^\]]+)\]\((\/[^)\s]+)\)|(@[a-z0-9._=/+-]+:[a-z0-9.-]+(?::\d+)?)/gi;

/** HTML `formatted_body` for a Matrix message: people become matrix.to
 *  links so bots are notified, in-app mentions become ordinary links. */
export function formattedMentionBody(text: string, names: ReadonlyMap<string, string> = new Map()): string {
  let out = "";
  let last = 0;
  for (const m of text.matchAll(BODY_TOKEN)) {
    const at = m.index;
    out += escapeHtml(text.slice(last, at)).replace(/\n/g, "<br/>");
    if (m[1] !== undefined && m[2] !== undefined) {
      out += `<a href="${escapeHtml(m[2])}">${escapeHtml(m[1])}</a>`;
    } else if (m[3] !== undefined) {
      const id = m[3];
      const label = names.get(id) ?? id;
      out += `<a href="https://matrix.to/#/${id}">${escapeHtml(label)}</a>`;
    }
    last = at + m[0].length;
  }
  out += escapeHtml(text.slice(last)).replace(/\n/g, "<br/>");
  return out;
}

/** The fields a Matrix `m.room.message` needs so mentions notify. */
export function chatMessagePayload(
  body: string,
  names: ReadonlyMap<string, string> = new Map(),
  extraIds: string[] = [],
): { body: string; format?: string; formatted_body?: string; "m.mentions": { user_ids: string[] } } {
  const user_ids = [...new Set([...extractMxids(body), ...extraIds])];
  const hasLinks = /\[[^\]]+\]\(\/[^)\s]+\)/.test(body);
  const content: { body: string; format?: string; formatted_body?: string; "m.mentions": { user_ids: string[] } } = {
    body,
    "m.mentions": { user_ids },
  };
  if (user_ids.length > 0 || hasLinks) {
    content.format = "org.matrix.custom.html";
    content.formatted_body = formattedMentionBody(body, names);
  }
  return content;
}

const FILE_AT = /\[@([^\]\n]+)\]\((\/[^)\s]+)\)/y;
const ISSUE_AT = /\[([A-Z][A-Z0-9]{1,5}-\d+) ([^\]]*)\]\((\/git\/issues\/\1)\)/y;
const MD_AT = /\[([^\]\n]+)\]\((\/[^)\s]+)\)/y;
const MXID_AT = /@[a-z0-9._=/+-]+:[a-z0-9.-]+(?::\d+)?/y;
const PERSON_AT = /(?<![\w@./-])@([a-z](?:[a-z0-9._-]*[a-z0-9])?)/y;

function execAt(re: RegExp, text: string, i: number): RegExpExecArray | null {
  re.lastIndex = i;
  const m = re.exec(text);
  return m !== null && m.index === i ? m : null;
}

function personMention(name: string): Mention {
  return {
    kind: "person",
    id: `person:${name}`,
    label: name,
    detail: `@${name}`,
    person: {
      name,
      displayName: name,
      pronouns: "",
      about: "",
      accent: "teal",
      accentChosen: false,
      picture: null,
      banner: null,
    },
  };
}

function mxidMention(id: string): Mention {
  const local = id.replace(/^@/, "").split(":")[0] ?? id;
  return {
    kind: "person",
    id: `mx:${id}`,
    label: local,
    detail: "",
    matrixId: id,
    person: {
      name: local.replace(/^tag-/, ""),
      displayName: local,
      pronouns: "",
      about: "",
      accent: "teal",
      accentChosen: false,
      picture: null,
      banner: null,
    },
  };
}

/** Split stored Markdown into ordinary text and complete mentions, so a
 *  composer can draw chips while the value stays Markdown. The @ query
 *  still being typed (when `caret` is given) stays text. */
export function mentionSegments(text: string, caret?: number): MentionSegment[] {
  const skip = caret === undefined ? null : queryAt(text, caret);
  const skipEnd = skip === null || caret === undefined ? -1 : caret;
  const skipStart = skip?.start ?? -1;
  const out: MentionSegment[] = [];
  let i = 0;
  let buf = "";
  const flush = (): void => {
    if (buf !== "") {
      out.push({ kind: "text", text: buf });
      buf = "";
    }
  };
  while (i < text.length) {
    if (skip !== null && i >= skipStart && i < skipEnd) {
      buf += text.slice(i, skipEnd);
      i = skipEnd;
      continue;
    }
    const file = execAt(FILE_AT, text, i);
    if (file !== null && isMentionHref(file[2]!)) {
      flush();
      const label = file[1]!.trim();
      out.push({
        kind: "chip",
        raw: file[0],
        mention: { kind: "file", id: `md:${file[2]}`, label, detail: "", href: file[2]!, dir: false },
      });
      i += file[0].length;
      continue;
    }
    const issue = execAt(ISSUE_AT, text, i);
    if (issue !== null) {
      flush();
      out.push({
        kind: "chip",
        raw: issue[0],
        mention: { kind: "issue", id: `issue:${issue[1]}`, label: issue[2]!.trim() || issue[1]!, detail: issue[1]!, href: issue[3]!, key: issue[1]! },
      });
      i += issue[0].length;
      continue;
    }
    const md = execAt(MD_AT, text, i);
    if (md !== null && isMentionHref(md[2]!)) {
      flush();
      const href = md[2]!;
      const label = md[1]!.replace(/^@/, "").trim();
      const kind: Mention["kind"] = href.startsWith("/repos/issues/") ? "issue" : href.startsWith("/mail") ? "mail" : href.startsWith("/chat") ? "chat" : href.startsWith("/repos/") ? "git" : "file";
      const mention: Mention =
        kind === "issue"
          ? { kind: "issue", id: `md:${href}`, label, detail: "", href, key: label.split(/\s/)[0] ?? label }
          : kind === "file"
            ? { kind: "file", id: `md:${href}`, label, detail: "", href, dir: false }
            : { kind, id: `md:${href}`, label, detail: "", href };
      out.push({ kind: "chip", raw: md[0], mention });
      i += md[0].length;
      continue;
    }
    const mx = execAt(MXID_AT, text, i);
    if (mx !== null) {
      flush();
      out.push({ kind: "chip", raw: mx[0], mention: mxidMention(mx[0]) });
      i += mx[0].length;
      continue;
    }
    const person = execAt(PERSON_AT, text, i);
    if (person !== null) {
      const next = text[i + person[0].length];
      const complete = next === undefined || /[\s,.;:!?)]/.test(next);
      if (complete) {
        flush();
        out.push({ kind: "chip", raw: person[0], mention: personMention(person[1]!) });
        i += person[0].length;
        continue;
      }
    }
    buf += text[i]!;
    i += 1;
  }
  flush();
  return out;
}
