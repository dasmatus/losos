/* Find and replace for a page. The matches live in a plugin next to the
 * collaboration one: they are decorations, never written into the file, so
 * looking for a word changes no text and shows the same to everyone. A
 * search is over the words of each block, in reading order. */

import type { Node as PMNode } from "prosemirror-model";
import { Plugin, PluginKey, TextSelection, type Command } from "prosemirror-state";
import { Decoration, DecorationSet, type EditorView } from "prosemirror-view";

export interface Hit {
  from: number;
  to: number;
}

export interface FindState {
  query: string;
  caseSensitive: boolean;
  current: number;
  open: boolean;
  hits: Hit[];
  marks: DecorationSet;
}

type Query = Pick<FindState, "query" | "caseSensitive" | "current" | "open">;

export const findKey = new PluginKey<FindState>("paperFind");

function hitsOf(doc: PMNode, query: string, caseSensitive: boolean): Hit[] {
  if (query === "") return [];
  const needle = caseSensitive ? query : query.toLocaleLowerCase();
  const hits: Hit[] = [];
  doc.descendants((node, pos) => {
    if (!node.isTextblock) return;
    const text = caseSensitive ? node.textContent : node.textContent.toLocaleLowerCase();
    let at = 0;
    for (;;) {
      const found = text.indexOf(needle, at);
      if (found < 0) break;
      hits.push({ from: pos + 1 + found, to: pos + 1 + found + query.length });
      at = found + Math.max(1, query.length);
    }
  });
  return hits;
}

function make(doc: PMNode, from: Query): FindState {
  const hits = hitsOf(doc, from.query, from.caseSensitive);
  const current = hits.length === 0 ? 0 : Math.min(Math.max(0, from.current), hits.length - 1);
  const decorations = hits.map((hit, i) =>
    Decoration.inline(hit.from, hit.to, { class: i === current ? "paper-find-current" : "paper-find-hit" }),
  );
  return { ...from, current, hits, marks: DecorationSet.create(doc, decorations) };
}

/** One plugin per page: it keeps the query, the matches and their paint. */
export function findPlugin(): Plugin<FindState> {
  return new Plugin<FindState>({
    key: findKey,
    state: {
      init: (_config, state) => make(state.doc, { query: "", caseSensitive: false, current: 0, open: false }),
      apply(tr, previous) {
        const meta = tr.getMeta(findKey) as Partial<Query> | undefined;
        if (meta !== undefined) return make(tr.doc, { ...previous, ...meta });
        if (!tr.docChanged) return previous;
        return make(tr.doc, previous);
      },
    },
    props: {
      decorations(state) {
        return findKey.getState(state)?.marks ?? null;
      },
    },
  });
}

/** Change what is looked for, or whether the bar is showing. */
export const setFind = (patch: Partial<Query>): Command => (state, dispatch) => {
  const found = findKey.getState(state);
  if (found === undefined) return false;
  if (dispatch !== undefined) dispatch(state.tr.setMeta(findKey, patch));
  return true;
};

/** Typing in the find box: paint every match and land on the first one,
 * without taking the caret out of the box. Firefox's bar does this on each
 * keystroke. */
export const setFindQuery = (query: string, caseSensitive: boolean): Command => (state, dispatch) => {
  const found = findKey.getState(state);
  if (found === undefined) return false;
  const first = hitsOf(state.doc, query, caseSensitive)[0];
  if (dispatch !== undefined) {
    const tr = state.tr.setMeta(findKey, { query, caseSensitive, current: 0 });
    if (first !== undefined) tr.setSelection(TextSelection.create(tr.doc, first.from, first.to)).scrollIntoView();
    dispatch(tr);
  }
  return true;
};

/** Select the next (or previous) match, wrapping round. */
export const findStep = (by: number): Command => (state, dispatch) => {
  const found = findKey.getState(state);
  if (found === undefined || found.hits.length === 0) return false;
  const current = (found.current + by + found.hits.length) % found.hits.length;
  if (dispatch !== undefined) {
    const hit = found.hits[current]!;
    const tr = state.tr.setSelection(TextSelection.create(state.doc, hit.from, hit.to)).scrollIntoView();
    dispatch(tr.setMeta(findKey, { current }));
  }
  return true;
};

/** Put the replacement in the match the cursor is on. */
export const replaceHit = (replacement: string): Command => (state, dispatch) => {
  const found = findKey.getState(state);
  const hit = found?.hits[found.current];
  if (found === undefined || hit === undefined) return false;
  if (dispatch !== undefined) dispatch(state.tr.insertText(replacement, hit.from, hit.to).scrollIntoView());
  return true;
};

/** Replace every match, from the end so earlier positions stay put. */
export const replaceAllHits = (replacement: string): Command => (state, dispatch) => {
  const found = findKey.getState(state);
  if (found === undefined || found.hits.length === 0) return false;
  if (dispatch !== undefined) {
    const tr = state.tr;
    for (const hit of [...found.hits].reverse()) tr.insertText(replacement, hit.from, hit.to);
    dispatch(tr.scrollIntoView());
  }
  return true;
};

/** Run a find command without stealing focus from the find box. */
export function dispatchFind(view: EditorView | null, command: Command): void {
  if (view === null) return;
  command(view.state, (tr) => view.dispatch(tr), view);
}

/** Run a find command from a place that should end with the page focused. */
export function runFind(view: EditorView | null, command: Command): void {
  dispatchFind(view, command);
  view?.focus();
}
