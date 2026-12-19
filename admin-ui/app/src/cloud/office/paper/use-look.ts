/* The editor's half of a document's look: fetches the template its front
 * matter names and hands it to the layout plugin, puts the look on the
 * page, and adopts the print's @page rule while the document is open. */

import * as React from "react";
import type { EditorState } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import { layoutOf, setTemplate } from "./layout";
import { letterPrintRule, type Letter } from "./letter";
import type { Kind } from "./new";
import { DEFAULT_PAGE, printRule, properties } from "./page";
import { setsLook, setupOf, templateOf, type Setup } from "./setup";
import { applySetup, setupPrintRule } from "./setup-style";
import { templateBase } from "./template-source";

/** The page's header text, and its footer as text with null for each
 * page number, for the print's margin boxes. */
export function edgesOf(state: EditorState): { header: string | null; footer: (string | null)[] | null } {
  let header: string | null = null;
  let footer: (string | null)[] | null = null;
  state.doc.forEach((node) => {
    if (node.type.name === "page_header") header = node.textContent;
    if (node.type.name === "page_footer") {
      const parts: (string | null)[] = [];
      node.forEach((child) => {
        if (child.type.name === "page_number") parts.push(null);
        else if (child.isText) parts.push(child.text ?? "");
        else if (child.type.name === "hard_break") parts.push(" ");
      });
      footer = parts;
    }
  });
  return { header, footer };
}

/** The front matter's text, or null when the document has none. */
export function yamlOf(state: EditorState | null): string | null {
  const first = state?.doc.firstChild;
  return first?.type.name === "front_matter" ? String(first.attrs["yaml"]) : null;
}

export function useLook({
  view,
  state,
  kind,
  folder,
  page,
  letter,
}: {
  view: EditorView | null;
  state: EditorState | null;
  kind: Kind;
  folder: string;
  page: React.RefObject<HTMLElement | null>;
  letter: Letter | null;
}): { look: Setup; rule: string; print: (copy: HTMLElement) => void } {
  const yaml = yamlOf(state);
  const own = React.useMemo(() => properties(yaml), [yaml]);
  const named = templateOf(own);
  const bare = kind === "tmplt" && !setsLook(own);

  // The template, again whenever the name changes.
  React.useEffect(() => {
    if (view === null || kind === "slides") return;
    const ac = new AbortController();
    templateBase(own, kind, folder, ac.signal).then(
      (base) => {
        if (!ac.signal.aborted && !view.isDestroyed) view.dispatch(setTemplate(view.state.tr, base));
      },
      () => undefined,
    );
    return () => ac.abort();
    // `own` changes with every keystroke in the front matter; the name is what matters.
  }, [view, kind, folder, named, bare]);

  const plain = React.useMemo(() => setupOf({}), []);
  const look = (state === null ? null : layoutOf(state)?.setup) ?? plain;
  const shown = kind === "slides" ? null : look;
  React.useEffect(() => {
    if (page.current !== null) applySetup(page.current, shown);
  }, [page, shown]);

  const edges = state === null ? { header: null, footer: null } : edgesOf(state);
  // A letter prints inside its own margins (letter.ts), before any template's rule.
  const rule =
    letter !== null
      ? letterPrintRule(letter)
      : kind === "slides"
      ? printRule({ ...DEFAULT_PAGE, orientation: "landscape", margin: "narrow" }, edges.header, edges.footer)
      : setupPrintRule(look, edges.header, edges.footer);
  React.useEffect(() => {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(`@media print { ${rule} }`);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    return () => {
      document.adoptedStyleSheets = document.adoptedStyleSheets.filter((s) => s !== sheet);
    };
  }, [rule]);

  return { look, rule, print: (copy) => applySetup(copy, shown) };
}
