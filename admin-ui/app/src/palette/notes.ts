import * as React from "react";
import { StickyNote, Tag } from "@keyline-icons/react";
import { notesAddress } from "@/cloud/notes/address";
import { onNotesPage, openVault, quietGet, recentVault, shownVault } from "@/cloud/notes/vault-store";
import { sharedApp } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { folderOf } from "@/notes/links";
import { displayName, type Hit, type VaultNote } from "@/notes/vault";
import type { Item } from "./items";
import { fold } from "./match";
import { remoteItems, remoteNote } from "./remote-rows";
import type { Note } from "./row";
import { useRemote, type Answer } from "./sources";

/* The notes in the search: the vault Notes has open, else the one it opens
 * by itself. A note is found by its name, its aliases and its text, and
 * `#` finds tags. On the Notes page the group comes first, and before
 * anything is typed it holds the notes changed last. */

type Found =
  | { kind: "note"; root: string; path: string; name: string; aliases: string; line: string | null }
  | { kind: "tag"; root: string; tag: string; count: number };

export interface NotesGroup {
  items: Item[];
  note: Note;
  /** Listed before everything else but the page's own actions. */
  first: boolean;
  /** Whether this file, by its path in LosOS Cloud, is in the group. */
  lists: (path: string | undefined) => boolean;
}

function found(root: string, note: VaultNote, line: string | null): Found {
  return { kind: "note", root, path: note.path, name: displayName(note), aliases: note.aliases.join(" "), line };
}

async function searchNotes(query: string, signal: AbortSignal): Promise<Answer<Found>> {
  const root = openVault();
  const vault = await recentVault(root, signal);
  if (vault === null) return { items: [] };
  const all = [...vault.byPath.values()];
  if (query === "") return { items: all.sort((a, b) => b.mtime - a.mtime).map((note) => found(root, note, null)) };
  const wanted = fold(query);
  const tags = !query.startsWith("#")
    ? []
    : vault.tagCounts().filter(({ tag }) => fold(tag).includes(wanted.slice(1))).map(({ tag, count }): Found => ({ kind: "tag", root, tag, count }));
  const { hits } = await quietGet<{ hits: Hit[] }>(`/notes/search?path=${encodeURIComponent(root)}&q=${encodeURIComponent(query)}`, signal);
  const lines = new Map<string, string>();
  for (const hit of hits) if (!lines.has(hit.path)) lines.set(hit.path, hit.text);
  // A note found by its name alone has an empty line.
  const words = wanted.split(/\s+/);
  const named = all.filter((note) => words.every((word) => fold(`${displayName(note)} ${note.aliases.join(" ")}`).includes(word)));
  const inText = [...lines.keys()].flatMap((path) => vault.byPath.get(path) ?? []).filter((note) => !named.includes(note));
  return { items: [...tags, ...[...named, ...inText].map((note) => found(root, note, lines.get(note.path) || null))] };
}

/** A line as alternating plain and matched runs, begun near the match. */
export function marked(line: string, query: string): string[] {
  const words = query.trim().split(/\s+/).filter((word) => word !== "");
  if (words.length === 0) return [line];
  const pattern = new RegExp(`(${words.map((word) => word.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join("|")})`, "gi");
  const at = line.search(pattern);
  return (at > 40 ? `…${line.slice(at - 30)}` : line).split(pattern);
}

function toItem(value: Found, query: string): Item {
  if (value.kind === "tag") {
    return {
      id: `note-tag-${value.tag}`,
      group: "notes",
      title: `#${value.tag}`,
      location: String(value.count),
      icon: Tag,
      target: { kind: "href", href: notesAddress(value.root, { tag: value.tag }) },
    };
  }
  return {
    id: `note-${value.path}`,
    group: "notes",
    title: value.name,
    location: folderOf(value.path),
    ...(value.line === null ? {} : { snippet: marked(value.line, query) }),
    words: `${value.aliases} ${value.line ?? ""}`,
    icon: StickyNote,
    target: { kind: "href", href: notesAddress(value.root, { note: value.path }) },
  };
}

function plainPath(path: string): string {
  return path.replace(/^\/+/, "");
}

export function useNotes(query: string, wanted: boolean): NotesGroup {
  const t = useT();
  const first = onNotesPage();
  const enabled = wanted && (first || sharedApp("cloud"));
  const remote = useRemote(enabled, query, first ? 0 : 2, searchNotes);
  const items = remoteItems(remote, query, (value) => toItem(value, query));
  const paths = React.useMemo(() => {
    const values = remote.kind === "ready" ? remote.items : [];
    return new Set(values.flatMap((value) => (value.kind === "note" ? [plainPath(`${value.root}/${value.path}`)] : [])));
  }, [remote]);
  return {
    items,
    note: shownVault(openVault()) === null && !first ? null : remoteNote(remote, { busy: "palette.notes.looking", failed: "palette.notes.failed" }, t),
    first,
    lists: (path) => path !== undefined && paths.has(plainPath(path)),
  };
}
