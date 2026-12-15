/* Numbers on the page while a document is edited: each numbered caption
 * gets its label ("Figure 2:"), a `<Ref>` names the number it points at,
 * and a list of figures lists them, all recounted as the document
 * changes (numbering.ts). The labels are decorations, so the document
 * itself only ever holds the caption the author wrote; the page draws
 * them from `data-label` (figures.css). */

import type { Node as PMNode } from "prosemirror-model";
import { Plugin, PluginKey, type EditorState } from "prosemirror-state";
import { Decoration, DecorationSet, type EditorView } from "prosemirror-view";
import { findNumbered, labelOf, numberingOf, type Numbered } from "./numbering";
import { docLang, type ViewContext, type ViewLabel } from "./views";

interface Counted {
  list: Numbered[];
  decorations: DecorationSet;
}

function element(tag: string, cls: string, text?: string): HTMLElement {
  const e = document.createElement(tag);
  e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
}

/** A table's caption is no part of its cells, so it is drawn above it. */
function tableCaption(caption: string, label: string): HTMLElement {
  const c = element("div", "paper-table-caption");
  c.contentEditable = "false";
  c.append(element("span", "mdx-caption-label", `${label}:`), document.createTextNode(` ${caption}`));
  return c;
}

function count(state: EditorState, lang: string): Counted {
  const list = numberingOf(state.doc);
  const decorations: Decoration[] = [];
  for (const entry of list) {
    const node = state.doc.nodeAt(entry.pos);
    if (node === null) continue;
    const label = labelOf(entry, lang);
    if (node.type.name === "table") {
      decorations.push(Decoration.widget(entry.pos + 1, () => tableCaption(entry.caption, label), { side: -1, key: `${entry.id}:${label}:${entry.caption}` }));
    } else {
      decorations.push(Decoration.node(entry.pos, entry.pos + node.nodeSize, { "data-label": `${label}:`, id: entry.id }));
    }
  }
  state.doc.descendants((node, pos) => {
    if (node.type.name !== "ref") return true;
    const found = findNumbered(list, String(node.attrs["to"]));
    const attrs = found === null ? { "data-label": String(node.attrs["to"]), class: "is-missing" } : { "data-label": labelOf(found, lang) };
    decorations.push(Decoration.node(pos, pos + node.nodeSize, attrs));
    return false;
  });
  return { list, decorations: DecorationSet.create(state.doc, decorations) };
}

/** The language a document's front matter names, else the page's. */
function langOf(state: EditorState, ctx: ViewContext): string {
  return docLang(state.doc) ?? ctx.locale;
}

/** Puts each numbered figure's label at the start of its caption: the
 * label is on the figure (a decoration), the caption is the view's. */
function labelCaptions(view: EditorView) {
  for (const cap of view.dom.querySelectorAll<HTMLElement>("figure > figcaption, figure > .paper-figure-caption")) {
    const label = cap.parentElement!.dataset["label"];
    let span = cap.firstElementChild;
    if (!(span instanceof HTMLElement) || !span.classList.contains("mdx-caption-label")) {
      if (label === undefined) continue;
      span = element("span", "mdx-caption-label");
      cap.prepend(span, document.createTextNode(" "));
    }
    (span as HTMLElement).textContent = label ?? "";
  }
}

/** Fills every list of figures on the page with the entries of its kind. */
function fillLists(view: EditorView, ctx: ViewContext, key: PluginKey<Counted>) {
  labelCaptions(view);
  const lists = view.dom.querySelectorAll<HTMLOListElement>(".paper-lof-list");
  const { list } = key.getState(view.state)!;
  const lang = langOf(view.state, ctx);
  for (const ol of lists) {
    const items = list.filter((e) => e.kind === ol.dataset["kind"]);
    ol.replaceChildren(
      ...(items.length === 0
        ? [element("li", "paper-placeholder", ctx.label(`lof.empty.${ol.dataset["kind"]}` as ViewLabel))]
        : items.map((e) => {
            const li = element("li", "paper-lof-item");
            li.append(element("span", "mdx-caption-label", `${labelOf(e, lang)}:`), document.createTextNode(` ${e.caption}`));
            li.dataset["target"] = e.id;
            return li;
          })),
    );
  }
}

/** A list of figures: its title and a list the plugin fills. */
export function lofView(ctx: ViewContext) {
  return (first: PMNode) => {
    const nav = element("nav", "mdx-lof");
    const kind = String(first.attrs["kind"]);
    nav.append(element("p", "mdx-lof-title", String(first.attrs["title"]) || ctx.label(`lof.${kind}` as ViewLabel)));
    const ol = element("ol", "paper-lof-list");
    ol.dataset["kind"] = kind;
    nav.append(ol);
    return { dom: nav, update: (next: PMNode) => next.type.name === "lof" && next.eq(first), ignoreMutation: () => true };
  };
}

export function figuresPlugin(ctx: ViewContext) {
  const key = new PluginKey<Counted>("paper-figures");
  return new Plugin<Counted>({
    key,
    state: {
      init: (_, state) => count(state, langOf(state, ctx)),
      apply: (tr, old, _prev, state) => (tr.docChanged ? count(state, langOf(state, ctx)) : old),
    },
    props: { decorations: (state) => key.getState(state)!.decorations },
    view: (view) => {
      fillLists(view, ctx, key);
      return {
        update: (v, prev) => {
          if (v.state.doc !== prev.doc) fillLists(v, ctx, key);
        },
      };
    },
  });
}
