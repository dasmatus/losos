import type { Extension } from "@codemirror/state";
import { EditorView, ViewPlugin } from "@codemirror/view";
import { suggestions } from "@/components/editor/suggestions";
import { linkWords, type Known, type Spot } from "@/lib/code-help/links";
import { NOTE_EXT, noteName } from "@/notes/links";
import type { Vault } from "@/notes/vault";
import { cloudSource } from "./api";

/* What Notes adds to the editor: links and tags offer what the vault has,
 * and every change is reported so the page can draw the note beside the
 * text. The vault is read through a getter, since the editor starts once
 * and the vault keeps changing. */

/** How a link names a note: its bare name when that is unique, else its
 * path without the extension, as Obsidian writes them. */
export function linkName(vault: Vault, path: string): string {
  const name = noteName(path);
  const same = vault.notes.filter((n) => noteName(n.path).toLowerCase() === name.toLowerCase());
  return same.length > 1 ? path.replace(NOTE_EXT, "") : name;
}

/** What the links and tags of a note can name. */
export function noteWords(vault: () => Vault | null, note: string): Extension {
  const heading = async (v: Vault, target: string): Promise<Known> => {
    const from = v.notes.find((n) => note.endsWith(`/${n.path}`))?.path;
    const found = v.find(target, from);
    if (found === null) return {};
    return { target: await cloudSource(v.index.root).text(found.path) };
  };
  const known = (spot: Spot): Known | Promise<Known> => {
    const v = vault();
    if (v === null) return {};
    if (spot.tag !== undefined) return { tags: v.tagCounts().map((one) => one.tag) };
    if (spot.heading === undefined) return { pages: v.notes, files: v.index.files.map((file) => file.path) };
    return spot.heading === "" ? {} : heading(v, spot.heading).catch(() => ({}));
  };
  return suggestions([linkWords({ known })]);
}

/** Hands over the editor once it stands, and null when it goes. */
export function onView(set: (view: EditorView | null) => void): Extension {
  return ViewPlugin.define((view) => {
    set(view);
    return { destroy: () => set(null) };
  });
}

/** Calls `onText` with the whole text after each change. */
export function onText(callback: (text: string) => void): Extension {
  return EditorView.updateListener.of((update) => {
    if (update.docChanged) callback(update.state.doc.toString());
  });
}
