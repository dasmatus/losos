/* A document (`.paper`), a presentation (`.slides`) or a letterhead
 * template (`.tmplt`) in LosOS Office,
 * edited as it looks: the formatting bar above the page (ribbon.tsx), the
 * fields of the selected part under it (fields.tsx), and the page itself,
 * sized and margined by the document's page setup.
 *
 * The file is MDX, read and written by losos-mdx in the page
 * (src/mdx/). Everyone in the file edits the same shared text as LosOS
 * Cloud's text editor and Notes do (sync.ts), and the box writes the file
 * a moment after the typing stops, so there is nothing to save. Nothing in
 * a document runs: the page draws each component itself.
 *
 * A presentation is a run of `<Slide>`s: the strip on the left draws them,
 * the page shows each as a 16:9 card, and Present plays them full screen.
 * Print, or Save as PDF in the print dialog, prints the page with its
 * header, footer and page numbers in the margins. */

import * as React from "react";
import { useNavigate } from "react-router-dom";
import { baseKeymap, chainCommands, exitCode } from "prosemirror-commands";
import { dropCursor } from "prosemirror-dropcursor";
import { gapCursor } from "prosemirror-gapcursor";
import { keymap } from "prosemirror-keymap";
import { EditorState, Plugin, PluginKey, TextSelection } from "prosemirror-state";
import { goToNextCell, tableEditing } from "prosemirror-tables";
import { Decoration, DecorationSet, EditorView } from "prosemirror-view";
import type { Node as PMNode } from "prosemirror-model";
import { WebsocketProvider } from "y-websocket";
import * as Y from "yjs";
import { KeylineIcon } from "@/lib/icon";

import { Badge } from "@/components/ui/badge";
import { Button, buttonVariants } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { getProfile, type Profile } from "@/lib/api";
import { useLocale, useT } from "@/lib/i18n-react";
import { intlTag } from "@/lib/i18n";
import { cn, setCssVar } from "@/lib/utils";
import { schema } from "@/mdx/schema";
import { loadMdx, type Resolver } from "@/mdx/wasm";
import { cloud, CloudError, contentUrl, joinPath, parentOf, upload, type Entry } from "../../api";
import { collab, type DocMeta } from "../../collab/api";
import type { Connection, Presence } from "../../collab/editor";
import { Faces } from "../../collab/faces";
import { accentFor, nameOf as loginOf } from "../../collab/people";
import { NameDialog, explain } from "../../dialogs";
import { postOfficeComment } from "./chat";
import { contextSections } from "./context";
import {
  applyMark,
  clearFormatting,
  deleteSlide,
  duplicateSlide,
  hardBreak,
  indent,
  insertBlock,
  insertSlideAfter,
  marks as M,
  markdownRules,
  moveSlide,
  outdent,
  setStyle,
  slideIndexAt,
  slideLayoutAt,
  splitItem,
  toggle,
  toggleList,
  today,
} from "./commands";
import { Fields } from "./fields";
import { FindBar } from "./find-bar";
import { findPlugin } from "./find";
import { SelectionBar } from "./selection-bar";
import { ShortcutsDialog } from "./shortcuts";
import { DEFAULT_PAGE, pageOf, printRule, properties, TEMPLATE_PRINT_RULE, withPage, type PageSetup } from "./page";
import { drawMarks, letterOf, letterPrintRule, useLetterSheet } from "./letter";
import { PageMenu } from "./page-menu";
import { PageSetupDialog } from "./page-setup";
import { Filmstrip, Presenter, slidesOf, type SlideCommand } from "./present";
import { isPacked, kindOf } from "./new";
import { Ribbon, type RibbonTab } from "./ribbon";
import { paperSync, STEP, syncKey } from "./sync";
import { nodeViews, tocPlugin, type ViewLabel } from "./views";
import { figuresPlugin } from "./figures";
import { autolinks, taskBoxes } from "./gfm";
import "prosemirror-view/style/prosemirror.css";
import "prosemirror-tables/style/tables.css";
import "prosemirror-gapcursor/style/gapcursor.css";
import "./paper.css";
import "./figures.css";
import "../template.css";
import "./letter.css";
import { ArrowLeft, Play, Printer } from "@keyline-icons/react";

/** The shared text's name; the box uses the same (room.rs, TEXT). */
const TEXT = "content";

interface Comment {
  from: number;
  id: string | null;
  text: string;
  author: string | null;
  date: string | null;
  quote: string;
}

function commentsOf(state: EditorState): Comment[] {
  const out: Comment[] = [];
  const type = schema.marks["comment"]!;
  let last: { mark: unknown; comment: Comment; end: number } | null = null;
  state.doc.descendants((node, pos) => {
    if (!node.isInline) return true;
    const mark = type.isInSet(node.marks);
    if (mark === undefined) return false;
    if (last !== null && last.mark === mark && last.end === pos) {
      last.comment.quote += node.textContent;
      last.end = pos + node.nodeSize;
      return false;
    }
    const comment = {
      from: pos,
      id: (mark.attrs["id"] as string | null) ?? null,
      text: String(mark.attrs["text"]),
      author: (mark.attrs["author"] as string | null) ?? null,
      date: (mark.attrs["date"] as string | null) ?? null,
      quote: node.textContent,
    };
    out.push(comment);
    last = { mark, comment, end: pos + node.nodeSize };
    return false;
  });
  return out;
}

/** The page positions of a mark with this id, so a chat link can find the
 *  sentence even after other text has been edited around it. */
function commentRange(doc: PMNode, id: string): { from: number; to: number } | null {
  let from: number | null = null;
  let to: number | null = null;
  const type = schema.marks["comment"]!;
  doc.descendants((node, pos) => {
    const mark = type.isInSet(node.marks);
    if (mark === undefined || mark.attrs["id"] !== id) return true;
    if (from === null) from = pos;
    to = pos + node.nodeSize;
    return false;
  });
  return from === null || to === null ? null : { from, to };
}

/** Where `quote` is now, nearest the selection it came from. A comment is
 *  posted before its mark is applied, so another edit can land in between. */
function quoteRange(doc: PMNode, quote: string, near: number): { from: number; to: number } | null {
  let best: { from: number; to: number } | null = null;
  doc.descendants((node, pos) => {
    if (!node.isText) return true;
    const at = (node.text ?? "").indexOf(quote);
    if (at < 0) return false;
    const found = { from: pos + at, to: pos + at + quote.length };
    if (best === null || Math.abs(found.from - near) < Math.abs(best.from - near)) best = found;
    return false;
  });
  return best;
}

const commentTargetKey = new PluginKey<DecorationSet>("paper-comment-target");

/** A short-lived highlight on the sentence a chat link opened. */
function commentTargetPlugin() {
  return new Plugin<DecorationSet>({
    key: commentTargetKey,
    state: {
      init: () => DecorationSet.empty,
      apply: (tr, set) => {
        const range = tr.getMeta(commentTargetKey) as { from: number; to: number } | null | undefined;
        if (range === undefined) return set.map(tr.mapping, tr.doc);
        if (range === null) return DecorationSet.empty;
        return DecorationSet.create(tr.doc, [Decoration.inline(range.from, range.to, { class: "paper-comment-target" })]);
      },
    },
    props: {
      decorations: (state) => commentTargetKey.getState(state) ?? DecorationSet.empty,
    },
  });
}

/** The page's header text, and its footer as text with null for each
 * page number, for the print's margin boxes. */
function edgesOf(state: EditorState): { header: string | null; footer: (string | null)[] | null } {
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

/** The address of a picture beside the document, by the name it is
 * written with. Other sites' pictures are not fetched from the box's
 * pages. */
function pictureUrl(folder: string, src: string, packed?: string): string | null {
  if (src === "" || /^[a-z][a-z0-9+.-]*:/i.test(src) || src.startsWith("//")) return null;
  /* A packed document keeps its pictures inside the file: the box serves them by name. */
  if (packed !== undefined) return `/cloud/api/office/media/${encodeURIComponent(packed)}/${encodeURIComponent(src.replace(/^\.\//, ""))}`;
  const parts = joinPath(folder, src.replace(/^\.\//, "")).split("/");
  const out: string[] = [];
  for (const p of parts) {
    if (p === "..") out.pop();
    else if (p !== "." && p !== "") out.push(p);
  }
  return contentUrl(out.join("/"));
}

export function PaperOffice({ entry: first, onClose }: { entry: Entry; onClose: () => void }) {
  const t = useT();
  const locale = useLocale();
  const [entry, setEntry] = React.useState(first);
  const navigate = useNavigate();
  const kind = kindOf(entry.name);
  const folder = parentOf(entry.path);
  const packedId = isPacked(entry.name) ? String(entry.id) : undefined;
  const [meta, setMeta] = React.useState<DocMeta | null>(null);
  const [error, setError] = React.useState<unknown>(null);
  const [ready, setReady] = React.useState(false);
  const [connection, setConnection] = React.useState<Connection>("connecting");
  const [people, setPeople] = React.useState<Presence[]>([]);
  const [view, setView] = React.useState<EditorView | null>(null);
  const [state, setState] = React.useState<EditorState | null>(null);
  const [setup, setSetup] = React.useState(false);
  const [renaming, setRenaming] = React.useState(false);
  const [presenting, setPresenting] = React.useState<number | null>(null);
  const [pictureError, setPictureError] = React.useState<string | null>(null);
  const [commentBusy, setCommentBusy] = React.useState(false);
  const [commentError, setCommentError] = React.useState<string | null>(null);
  const [findOpen, setFindOpen] = React.useState(false);
  const [findTick, setFindTick] = React.useState(0);
  const [findReplace, setFindReplace] = React.useState(false);
  const [shortcuts, setShortcuts] = React.useState(false);
  const [pageMenu, setPageMenu] = React.useState<{ x: number; y: number } | null>(null);
  const [tab, setTab] = React.useState<RibbonTab>("home");
  const [zoom, setZoom] = React.useState(1);
  const [showFilmstrip, setShowFilmstrip] = React.useState(true);
  const [showComments, setShowComments] = React.useState(true);
  const mountRef = React.useRef<HTMLDivElement>(null);
  const deskRef = React.useRef<HTMLDivElement>(null);
  const fileInput = React.useRef<HTMLInputElement>(null);
  const history = React.useRef<{ undo: () => boolean; redo: () => boolean } | null>(null);
  const commentTargetRef = React.useRef<string | null>(null);
  const openFind = React.useRef<(replace?: boolean) => void>(() => {});
  const openShortcuts = React.useRef<() => void>(() => {});

  React.useEffect(() => {
    openFind.current = (replace = false) => {
      setFindReplace(replace);
      setFindOpen(true);
      setFindTick((n) => n + 1);
    };
    openShortcuts.current = () => setShortcuts(true);
  }, []);
  React.useEffect(() => {
    setCssVar(deskRef.current, "--paper-zoom", String(zoom));
  }, [zoom]);

  React.useEffect(() => {
    loadMdx().then(
      () => setReady(true),
      (e: unknown) => setError(e),
    );
  }, []);

  React.useEffect(() => {
    const ac = new AbortController();
    collab.doc(entry.id, undefined, ac.signal).then(setMeta, (e: unknown) => {
      if (!ac.signal.aborted) setError(e);
    });
    return () => ac.abort();
  }, [entry.id]);

  React.useEffect(() => {
    document.title = `${entry.name} · LosOS`;
  }, [entry.name]);

  const login = meta === null ? null : loginOf(meta.me.address);
  const [profile, setProfile] = React.useState<Profile | null>(null);
  React.useEffect(() => {
    if (login === null) return;
    const ac = new AbortController();
    getProfile(login, { signal: ac.signal }).then(setProfile, () => {});
    return () => ac.abort();
  }, [login]);
  const me = React.useMemo(
    () =>
      meta === null
        ? null
        : { ...meta.me, accent: profile?.accent ?? accentFor(loginOf(meta.me.address)), picture: profile?.picture ?? null },
    [meta?.me.name, meta?.me.address, profile?.accent, profile?.picture],
  );
  const meRef = React.useRef(me);
  meRef.current = me;

  const readOnly = meta !== null && meta.perm !== "edit";
  const readOnlyRef = React.useRef(readOnly);
  readOnlyRef.current = readOnly;

  // Right-click on the page: the same actions as the ribbon and the find
  // bar, at the place the cursor or the selection already is. The shared
  // context-menu handler leaves editable text alone, so this menu is opened
  // from the ProseMirror view and drawn at the pointer (page-menu.tsx).
  const menuSpec = () => {
      if (readOnly || view === null || state === null) return null;
      const { from, to, empty } = state.selection;
      const selected = state.doc.textBetween(from, to, " ");
      const run = (cmd: import("prosemirror-state").Command) =>
        cmd(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
      const clipboard = async (cut: boolean) => {
        if (empty || navigator.clipboard === undefined) return;
        try {
          await navigator.clipboard.writeText(selected);
        } catch {
          return;
        }
        if (cut) view.dispatch(view.state.tr.delete(from, to).setMeta(STEP, true));
        view.focus();
      };
      const slide = kind === "slides" ? Math.max(0, slideIndexAt(state)) : -1;
      return {
        label: t(kind === "slides" ? "paper.kind.slides" : "paper.kind.paper"),
        sections: [
          ...contextSections(state, view, t, run),
          [
            { id: "undo", label: t("office.tool.undo"), keys: ["Ctrl Z"], onSelect: () => history.current?.undo() },
            { id: "redo", label: t("office.tool.redo"), keys: ["Ctrl Y"], onSelect: () => history.current?.redo() },
          ],
          [
            { id: "cut", label: t("paper.menu.cut"), keys: ["Ctrl X"], hidden: empty, onSelect: () => void clipboard(true) },
            { id: "copy", label: t("paper.menu.copy"), keys: ["Ctrl C"], hidden: empty, onSelect: () => void clipboard(false) },
          ],
          [
            { id: "bold", label: t("office.tool.bold"), keys: ["Ctrl B"], onSelect: () => run(toggle("strong")) },
            { id: "italic", label: t("office.tool.italic"), keys: ["Ctrl I"], onSelect: () => run(toggle("em")) },
            { id: "underline", label: t("paper.underline"), keys: ["Ctrl U"], onSelect: () => run(toggle("underline")) },
            { id: "highlight", label: t("office.md.highlight"), keys: ["Ctrl Shift H"], onSelect: () => run(toggle("highlight")) },
            { id: "link", label: t("office.tool.link"), keys: ["Ctrl K"], onSelect: () => run(applyMark(M["link"]!.create({ href: "https://" }), "https://")) },
            {
              id: "comment",
              label: t("paper.insert.comment"),
              onSelect: () => run(applyMark(M["comment"]!.create({ text: t("paper.comment.new"), author: login ?? "", date: today() }), t("paper.comment.new"))),
            },
            { id: "clear", label: t("paper.format.clear"), keys: ["Ctrl Shift \\"], hidden: empty, onSelect: () => run(clearFormatting) },
          ],
          [
            { id: "find", label: t("paper.find.title"), keys: ["Ctrl F"], onSelect: () => openFind.current() },
            { id: "findReplace", label: t("paper.find.replaceTitle"), keys: ["Ctrl H"], onSelect: () => openFind.current(true) },
            { id: "shortcuts", label: t("paper.shortcuts"), keys: ["Ctrl /"], onSelect: () => setShortcuts(true) },
          ],
          [
            { id: "newSlide", label: t("office.tool.newSlide"), keys: ["Ctrl M"], hidden: kind !== "slides", onSelect: () => run(insertSlideAfter(slide)) },
            { id: "duplicateSlide", label: t("paper.slide.duplicate"), keys: ["Ctrl Shift D"], hidden: kind !== "slides", onSelect: () => run(duplicateSlide(slide)) },
            { id: "deleteSlide", label: t("paper.slide.delete"), danger: true, hidden: kind !== "slides", onSelect: () => run(deleteSlide(slide)) },
            { id: "pageSetup", label: t("paper.pageSetup"), hidden: kind !== "paper", onSelect: () => setSetup(true) },
            { id: "print", label: t("paper.print"), keys: ["Ctrl P"], onSelect: () => printPage() },
            ...(packedId === undefined ? [{ id: "pack", label: t("paper.pack"), onSelect: () => void packDocument() }] : []),
          ],
        ],
      };
  };
  const shownMenu = pageMenu === null ? null : menuSpec();

  const resolver: Resolver = React.useMemo(
    () => ({ file: (target: string) => pictureUrl(folder, target, packedId), href: (path: string, sub: string) => (sub ? `${path}#${sub}` : path) }),
    [folder, packedId],
  );

  const labelsRef = React.useRef(t);
  labelsRef.current = t;

  // A new link in the address bar is a new sentence to reveal.
  React.useEffect(() => {
    const reset = () => {
      commentTargetRef.current = null;
    };
    window.addEventListener("hashchange", reset);
    return () => window.removeEventListener("hashchange", reset);
  }, []);

  // The page: ProseMirror over the shared text, for this file.
  React.useEffect(() => {
    const host = mountRef.current;
    if (!ready || meta === null || host === null) return;
    const doc = new Y.Doc();
    const ytext = doc.getText(TEXT);
    const provider = new WebsocketProvider(collab.server(), "ws", doc, {
      params: collab.params(entry.id),
      disableBc: true,
    });
    const awareness = provider.awareness;
    if (meRef.current !== null) awareness.setLocalStateField("user", meRef.current);
    provider.on("status", ({ status }: { status: string }) => {
      if (status !== "connected") setConnection(status === "connecting" ? "connecting" : "offline");
    });
    provider.on("sync", (synced: boolean) => {
      if (synced) setConnection("live");
    });
    provider.on("connection-close", () => setConnection("offline"));
    const presence = () => {
      const out: Presence[] = [];
      awareness.getStates().forEach((s, client) => {
        const user = (s as { user?: Presence["user"] }).user;
        if (user !== undefined && typeof user.name === "string") out.push({ client, user });
      });
      setPeople(out);
    };
    awareness.on("change", presence);
    presence();

    const sync = paperSync(ytext, awareness);
    history.current = sync;
    const label = (key: ViewLabel) => labelsRef.current(key.startsWith("callout.") ? (`office.md.${key}` as never) : key.startsWith("layout.") ? (`paper.${key}` as never) : (`paper.view.${key}` as never));
    const ctx = { picture: (src: string) => pictureUrl(folder, src, packedId), locale: intlTag(), label };
    const undoKey = () => sync.undo();
    const redoKey = () => sync.redo();
    const editorState = EditorState.create({
      schema,
      plugins: [
        ...sync.plugins,
        findPlugin(),
        markdownRules(),
        keymap({
          "Mod-f": () => {
            openFind.current();
            return true;
          },
          "Mod-h": () => {
            openFind.current(true);
            return true;
          },
          "Mod-/": () => {
            openShortcuts.current();
            return true;
          },
          "Mod-z": undoKey,
          "Mod-y": redoKey,
          "Mod-Shift-z": redoKey,
          "Mod-b": toggle("strong"),
          "Mod-i": toggle("em"),
          "Mod-u": toggle("underline"),
          "Mod-e": toggle("code"),
          "Mod-Shift-x": toggle("strike"),
          "Mod-Shift-h": toggle("highlight"),
          "Mod-Shift-\\": clearFormatting,
          "Mod-Alt-1": setStyle(1),
          "Mod-Alt-2": setStyle(2),
          "Mod-Alt-3": setStyle(3),
          "Mod-Alt-4": setStyle(4),
          "Mod-0": setStyle(0),
          "Mod-Shift-7": toggleList("numbers"),
          "Mod-Shift-8": toggleList("bullets"),
          "Mod-Shift-9": toggleList("tasks"),
          "Mod-m": (state, dispatch, view) => (kind === "slides" ? insertSlideAfter(Math.max(0, slideIndexAt(state)))(state, dispatch, view) : false),
          "Mod-Shift-d": (state, dispatch, view) => (kind === "slides" ? duplicateSlide(Math.max(0, slideIndexAt(state)))(state, dispatch, view) : false),
          "Mod-Shift-Backspace": (state, dispatch, view) => (kind === "slides" ? deleteSlide(Math.max(0, slideIndexAt(state)))(state, dispatch, view) : false),
          "Mod-Shift-Delete": (state, dispatch, view) => (kind === "slides" ? deleteSlide(Math.max(0, slideIndexAt(state)))(state, dispatch, view) : false),
          "Mod-Shift-ArrowUp": (state, dispatch, view) => (kind === "slides" ? moveSlide(Math.max(0, slideIndexAt(state)), -1)(state, dispatch, view) : false),
          "Mod-Shift-ArrowDown": (state, dispatch, view) => (kind === "slides" ? moveSlide(Math.max(0, slideIndexAt(state)), 1)(state, dispatch, view) : false),
          "Mod-k": applyMark(M["link"]!.create({ href: "https://" }), "https://"),
          "Mod-Enter": chainCommands(exitCode, insertBlock(schema.nodes["page_break"]!.create())),
          "Shift-Enter": hardBreak,
          Enter: splitItem,
          Tab: chainCommands(goToNextCell(1), indent),
          "Shift-Tab": chainCommands(goToNextCell(-1), outdent),
        }),
        keymap(baseKeymap),
        dropCursor({ class: "paper-drop" }),
        gapCursor(),
        tableEditing(),
        tocPlugin(ctx),
        figuresPlugin(ctx),
        autolinks(),
        taskBoxes(),
        commentTargetPlugin(),
      ],
    });
    const pm = new EditorView(host, {
      state: editorState,
      nodeViews: nodeViews(ctx),
      editable: () => !readOnlyRef.current,
      attributes: { class: "paper-text mdx-document", "aria-label": t("collab.label", { name: entry.name }), spellcheck: "true" },
      // The page never follows a link or opens what it shows.
      handleClickOn: (_v, _pos, _node, _nodePos, event) => (event.target as HTMLElement).closest("a") !== null,
      handleDOMEvents: {
        contextmenu: (_v, event) => {
          if (readOnlyRef.current) return false;
          const at = _v.posAtCoords({ left: event.clientX, top: event.clientY });
          if (at !== null && (at.pos < _v.state.selection.from || at.pos > _v.state.selection.to))
            _v.dispatch(_v.state.tr.setSelection(TextSelection.near(_v.state.doc.resolve(at.pos))));
          setPageMenu({ x: event.clientX, y: event.clientY });
          event.preventDefault();
          return true;
        },
      },
      // `this`, not `pm`: the sync plugin reads the room's text in while
      // the view is still being made.
      dispatchTransaction(this: EditorView, tr) {
        const next = this.state.apply(tr);
        this.updateState(next);
        setState(next);
      },
    });
    setView(pm);
    setState(pm.state);
    host.dataset["ready"] = "";
    return () => {
      awareness.off("change", presence);
      provider.destroy();
      pm.destroy();
      doc.destroy();
      history.current = null;
      setView(null);
      setState(null);
      delete host.dataset["ready"];
    };
    // One page per file; the page is keyed by the file.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [ready, meta === null, entry.id]);

  React.useEffect(() => {
    if (view !== null && me !== null) {
      // A profile read after the page opened: the others see it at once.
      view.dispatch(view.state.tr);
    }
  }, [me, view]);

  React.useEffect(() => {
    view?.setProps({ editable: () => !readOnly });
  }, [readOnly, view]);

  // The page setup and the print's page rule, from the front matter.
  const yaml = state?.doc.firstChild?.type.name === "front_matter" ? String(state.doc.firstChild.attrs["yaml"]) : null;
  const page = React.useMemo<PageSetup>(() => (ready ? pageOf(properties(yaml)) : DEFAULT_PAGE), [yaml, ready]);
  const edges = state === null ? { header: null, footer: null } : edgesOf(state);
  // A letter template's blocks and marks (letter.ts).
  const letter = React.useMemo(() => (ready ? letterOf(properties(yaml)) : null), [yaml, ready]);
  useLetterSheet(letter);
  React.useEffect(() => {
    const sheet = mountRef.current?.parentElement;
    if (sheet) drawMarks(sheet, letter);
  }, [letter]);
  // A letter prints inside its own margins: the blocks count from them.
  const rule =
    letter !== null
      ? letterPrintRule(letter)
      : kind === "tmplt"
      ? TEMPLATE_PRINT_RULE
      : printRule(kind === "slides" ? { size: "A4", orientation: "landscape", margin: "narrow" } : page, edges.header, edges.footer);
  React.useEffect(() => {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(`@media print { ${rule} }`);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    return () => {
      document.adoptedStyleSheets = document.adoptedStyleSheets.filter((s) => s !== sheet);
    };
  }, [rule]);

  const applyPage = (next: PageSetup) => {
    if (view === null) return;
    const text = withPage(yaml, next);
    const first = view.state.doc.firstChild;
    const tr = view.state.tr;
    if (first?.type.name === "front_matter") {
      if (text === "") tr.delete(0, first.nodeSize);
      else tr.setNodeMarkup(0, undefined, { yaml: text });
    } else if (text !== "") {
      tr.insert(0, schema.nodes["front_matter"]!.create({ yaml: text }));
    }
    view.dispatch(tr);
  };

  const deferred = React.useDeferredValue(state);
  const slides = React.useMemo(() => (deferred !== null && kind === "slides" && ready ? slidesOf(deferred.doc, resolver) : []), [deferred?.doc, kind, ready, resolver]);
  const current = React.useMemo(() => {
    if (state === null || kind !== "slides") return 0;
    const head = state.selection.from;
    let index = 0;
    slides.forEach((s, i) => {
      if (s.pos <= head) index = i;
    });
    return index;
  }, [state?.selection, slides, kind]);
  const goToSlide = (index: number) => {
    const s = slides[index];
    if (view === null || s === undefined) return;
    view.dispatch(view.state.tr.setSelection(TextSelection.near(view.state.doc.resolve(s.pos + 1))).scrollIntoView());
    view.focus();
  };

  // Printing prints a copy of the page on its own: the app around it is
  // hidden, and the editor's own strips (a component's label, the caret)
  // are left out by paper.css.
  const printPage = () => {
    if (view === null) return;
    const copy = document.createElement("div");
    copy.className = `paper-print mdx-document paper-print-${kind}${letter === null ? "" : " paper-print-letter"}`;
    const text = view.dom.cloneNode(true) as HTMLElement;
    text.removeAttribute("contenteditable");
    copy.append(text);
    drawMarks(copy, letter);
    document.body.append(copy);
    const done = () => {
      copy.remove();
      window.removeEventListener("afterprint", done);
    };
    window.addEventListener("afterprint", done);
    window.print();
  };

  const comments = state === null ? [] : commentsOf(state);
  const sync = state === null ? null : (syncKey.getState(state) ?? null);
  const counts = React.useMemo(() => {
    const text = state?.doc.textContent ?? "";
    const trimmed = text.trim();
    return { words: trimmed === "" ? 0 : trimmed.split(/\s+/).length, characters: text.length };
  }, [state?.doc]);
  const layout = state === null ? null : slideLayoutAt(state);

  // The filmstrip manages whole slides; each command is a step of its own
  // in the shared text, so one undo takes one slide action back.
  const slideCommand = (index: number, command: SlideCommand) => {
    if (view === null) return;
    const run = (cmd: import("prosemirror-state").Command) =>
      cmd(view.state, (tr) => view.dispatch(tr.setMeta(STEP, true)), view);
    if (command === "new") run(insertSlideAfter(index));
    else if (command === "duplicate") run(duplicateSlide(index));
    else if (command === "delete") run(deleteSlide(index));
    else if (command === "up") run(moveSlide(index, -1));
    else run(moveSlide(index, 1));
    view.focus();
  };

  // Only `.paper` offers the immediate chat comment on a text selection.
  const selected = React.useMemo(() => {
    if (state === null || kind !== "paper" || readOnly || state.selection.empty) return null;
    const { from, to } = state.selection;
    const quote = state.doc.textBetween(from, to, "\n").trim();
    return quote === "" ? null : { from, to, quote };
  }, [state, kind, readOnly]);

  // A link from chat is `#comment-<mark id>`. Once that mark arrives from
  // the shared text, reveal and highlight its sentence once.
  React.useEffect(() => {
    if (view === null || sync?.broken != null) return;
    const found = /^#comment-([A-Za-z0-9_-]+)$/.exec(window.location.hash);
    if (found === null) return;
    const id = found[1]!;
    if (commentTargetRef.current === id) return;
    const range = commentRange(view.state.doc, id);
    if (range === null) return;
    commentTargetRef.current = id;
    view.focus();
    view.dispatch(
      view.state.tr
        .setSelection(TextSelection.create(view.state.doc, range.from, range.to))
        .scrollIntoView()
        .setMeta(commentTargetKey, range),
    );
  }, [view, state?.doc, sync?.broken]);

  const commentOnSelection = async () => {
    if (view === null || selected === null || commentBusy) return;
    const { from, quote } = selected;
    const author = me?.name ?? login ?? "";
    const anchor = `c-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
    setCommentError(null);
    setCommentBusy(true);
    try {
      // Post first: a mark in the file with no event in chat would be a
      // comment whose link leads nowhere.
      await postOfficeComment({ fileId: entry.id, anchor, quote, author });
      const range = quoteRange(view.state.doc, quote, from) ?? selected;
      const mark = schema.marks["comment"]!.create({
        id: anchor,
        text: quote,
        author: author === "" ? null : author,
        date: new Date().toISOString(),
      });
      view.focus();
      view.dispatch(
        view.state.tr.addMark(range.from, range.to, mark).setMeta(STEP, true).setMeta(commentTargetKey, range),
      );
    } catch (err) {
      setCommentError(`${t("paper.comment.failed")}: ${explain(err)}`);
    } finally {
      setCommentBusy(false);
    }
  };

  /* A copy as one packed file, the pictures beside this one pulled in. The
   * original stays where it is. */
  const packDocument = async () => {
    setPictureError(null);
    try {
      const res = await fetch("/cloud/api/office/convert", {
        method: "POST",
        credentials: "same-origin",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ fileId: String(entry.id) }),
      });
      if (!res.ok) throw new Error(String(res.status));
      const made = (await res.json()) as { id?: string | number };
      if (made.id !== undefined) navigate(`/office/${made.id}`);
    } catch (err) {
      setPictureError(`${t("paper.packFailed")}: ${explain(err)}`);
    }
  };

  const addPicture = async (file: File) => {
    setPictureError(null);
    const dot = file.name.lastIndexOf(".");
    const base = dot > 0 ? file.name.slice(0, dot) : file.name;
    const ext = dot > 0 ? file.name.slice(dot) : "";
    for (let n = 1; n < 100; n++) {
      const name = n === 1 ? file.name : `${base} ${n}${ext}`;
      try {
        if (packedId !== undefined) {
          const res = await fetch(`/cloud/api/office/media/${encodeURIComponent(packedId)}/${encodeURIComponent(name)}`, { method: "PUT", credentials: "same-origin", body: file });
          if (!res.ok) throw new Error(String(res.status));
        } else await upload(joinPath(folder, name), file, { ifNew: true }).done;
        if (view !== null) {
          insertBlock(schema.nodes["figure"]!.create({ src: name, alt: base, caption: "" }))(view.state, view.dispatch, view);
          view.focus();
        }
        return;
      } catch (err) {
        if (err instanceof CloudError && err.code === "exists") continue;
        setPictureError(`${t("paper.pictureFailed")}: ${explain(err)}`);
        return;
      }
    }
  };

  if (error !== null) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-4 p-6 text-center">
        <p className="max-w-md text-sm text-muted">{explain(error)}</p>
        <Button variant="secondary" onClick={onClose}>
          {t("office.back")}
        </Button>
      </div>
    );
  }

  const loaded = view !== null && connection !== "connecting";
  const status = connection === "live" ? t("office.saved") : connection === "offline" ? t("office.md.offline") : t("collab.status.connecting");
  const ext = kind === "slides" ? ".slides" : kind === "tmplt" ? ".tmplt" : ".paper";

  return (
    <div className="flex h-full min-h-0 flex-col bg-ground text-ink" data-paper-office={kind}>
      <header data-testid="office-bar" className="paper-chrome-bar flex h-12 shrink-0 items-center gap-2 border-b border-hair bg-surface px-2 sm:px-3">
        <Button variant="ghost" size="sm" onClick={onClose}>
          <KeylineIcon icon={ArrowLeft} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <span className="max-sm:sr-only">{t("office.back")}</span>
        </Button>
        <span aria-hidden="true" className="h-5 w-px shrink-0 bg-line" />
        <div className="flex min-w-0 flex-col">
          <button
            type="button"
            className="truncate rounded-[4px] text-left text-sm leading-tight font-medium hover:underline focus-visible:outline-2 focus-visible:outline-accent disabled:no-underline"
            onClick={() => setRenaming(true)}
            disabled={readOnly || meta === null}
            title={t("office.md.rename")}
            data-testid="paper-name"
          >
            <h1 className="truncate">{entry.name}</h1>
          </button>
          {meta !== null && !readOnly && (
            <p className="truncate text-[12px] leading-tight text-muted" data-testid="office-saved" data-connection={connection} aria-live="polite">
              {status}
            </p>
          )}
        </div>
        <Badge variant="secondary" className="max-sm:hidden">
          {t(kind === "slides" ? "paper.kind.slides" : kind === "tmplt" ? "paper.kind.tmplt" : "paper.kind.paper")}
        </Badge>
        {readOnly && <Badge variant="secondary">{t("office.readOnly")}</Badge>}
        <span className="ml-auto" />
        {meta !== null && <Faces people={people} me={meta.me.address} />}
        <Tooltip>
          <TooltipTrigger render={<Button variant="ghost" size="icon-sm" aria-label={t("paper.print")} onClick={printPage} data-action="print" />}>
            <KeylineIcon icon={Printer} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          </TooltipTrigger>
          <TooltipContent side="bottom">{t("paper.print")}</TooltipContent>
        </Tooltip>
        {kind === "slides" && (
          <Button size="sm" onClick={() => setPresenting(current)} disabled={slides.length === 0} data-testid="paper-present">
            <KeylineIcon icon={Play} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <span className="max-sm:sr-only">{t("office.tool.present")}</span>
          </Button>
        )}
      </header>
      {!readOnly && (
        <div className="paper-chrome-bar">
          <Ribbon
            view={view}
            state={state}
            kind={kind}
            disabled={!loaded || (sync?.broken ?? null) !== null}
            me={login ?? ""}
            undo={() => {
              history.current?.undo();
              view?.focus();
            }}
            redo={() => {
              history.current?.redo();
              view?.focus();
            }}
            onPicture={() => fileInput.current?.click()}
            onPageSetup={() => setSetup(true)}
            onPrint={printPage}
            onPresent={() => setPresenting(current)}
            onFind={(replace) => openFind.current(replace)}
            onShortcuts={() => setShortcuts(true)}
            tab={tab}
            onTab={setTab}
            zoom={zoom}
            onZoom={setZoom}
            filmstrip={showFilmstrip}
            onFilmstrip={setShowFilmstrip}
            comments={showComments}
            onComments={setShowComments}
            layout={layout}
          />
          <Fields view={view} state={state} readOnly={readOnly} />
        </div>
      )}
      {sync !== null && sync.broken !== null && (
        <div role="alert" className="paper-chrome-bar flex items-center gap-3 border-b border-hair bg-warn/10 px-3 py-2 text-[13px]" data-testid="paper-broken">
          <span className="flex-1">{t("paper.broken", { error: sync.broken })}</span>
          <a href={`/cloud/edit/${entry.id}`} className={buttonVariants({ variant: "secondary", size: "sm" })}>
            {t("paper.openText")}
          </a>
        </div>
      )}
      {pictureError !== null && (
        <div role="alert" className="paper-chrome-bar border-b border-hair bg-crit/10 px-3 py-2 text-[13px]">
          {pictureError}
        </div>
      )}
      {commentError !== null && (
        <div role="alert" className="paper-chrome-bar border-b border-hair bg-crit/10 px-3 py-2 text-[13px]">
          {commentError}
        </div>
      )}
      <input
        ref={fileInput}
        type="file"
        accept="image/png,image/jpeg,image/gif,image/webp,image/svg+xml"
        className="hidden"
        onChange={(e) => {
          const file = e.target.files?.[0];
          e.target.value = "";
          if (file !== undefined) void addPicture(file);
        }}
      />

      <main className="relative flex min-h-0 flex-1" aria-busy={!loaded}>
        {findOpen && (
          <FindBar
            view={view}
            state={state}
            focusTick={findTick}
            replace={findReplace}
            onReplaceToggle={setFindReplace}
            onClose={() => setFindOpen(false)}
          />
        )}
        <SelectionBar
          view={view}
          state={state}
          me={login ?? ""}
          name={entry.name}
          path={entry.path}
          readOnly={readOnly}
          onComment={selected !== null ? () => void commentOnSelection() : undefined}
        />
        {kind === "slides" && showFilmstrip && (
          // The strip scrolls in the height the window leaves it. Without
          // min-h-0 the column grows with the slides and the shell clips them.
          <aside className="paper-chrome-bar flex h-full min-h-0 w-56 shrink-0 flex-col overflow-hidden border-r border-hair bg-surface max-md:hidden">
            <Filmstrip slides={slides} current={current} onPick={goToSlide} onCommand={slideCommand} onPresent={() => setPresenting(current)} />
          </aside>
        )}
        <div ref={deskRef} className="paper-desk min-h-0 min-w-0 flex-1 overflow-auto" data-testid="paper-desk">
          <div
            className={cn(
              "paper-page",
              kind === "slides"
                ? "paper-deck"
                : kind === "tmplt"
                  ? "paper-template"
                  : [`paper-size-${page.size.toLowerCase()}`, `paper-${page.orientation}`, `paper-margin-${page.margin}`],
              letter !== null && "paper-letter",
            )}
            data-testid="paper-page"
            data-size={page.size}
            data-orientation={page.orientation}
          >
            <div ref={mountRef} className="paper-mount" data-testid="paper-editor" />
          </div>
          {sync !== null && sync.problems.length > 0 && (
            <p className="paper-chrome-bar mx-auto mb-6 max-w-[210mm] text-center text-[12px] text-muted" data-testid="paper-problems">
              {t("paper.problems", { count: sync.problems.length })}
            </p>
          )}
        </div>
        {comments.length > 0 && showComments && (
          <aside className="paper-chrome-bar w-64 shrink-0 overflow-y-auto border-l border-hair bg-surface p-3 max-lg:hidden" data-testid="paper-comments">
            <h2 className="mb-2 text-[13px] font-medium">{t("paper.comments")}</h2>
            <ul className="flex flex-col gap-2">
              {comments.map((c, i) => (
                <li key={c.id ?? `${c.from}-${i}`}>
                  <button
                    type="button"
                    className="w-full rounded-control border border-line p-2 text-left text-[13px] hover:bg-sunk"
                    onClick={() => {
                      if (view === null) return;
                      view.dispatch(view.state.tr.setSelection(TextSelection.create(view.state.doc, c.from + 1)).scrollIntoView());
                      view.focus();
                    }}
                  >
                    <span className="block text-[11px] text-muted">
                      {c.author ?? ""}
                      {c.date !== null ? ` · ${new Intl.DateTimeFormat(intlTag(), { dateStyle: "medium" }).format(new Date(c.date))}` : ""}
                    </span>
                    <span className="block">{c.text}</span>
                    <span className="mt-1 block truncate text-[12px] text-faint">“{c.quote}”</span>
                  </button>
                </li>
              ))}
            </ul>
          </aside>
        )}
        {!loaded && (
          <div className="pointer-events-none absolute inset-0 flex items-center justify-center bg-ground/80">
            <Spinner size={28} label={t("office.opening", { name: entry.name })} />
          </div>
        )}
      </main>

      <footer className="paper-chrome-bar flex shrink-0 flex-wrap items-center gap-x-4 gap-y-1 border-t border-hair bg-surface px-3 py-1 text-[12px] text-muted" data-testid="paper-status">
        <span data-testid="paper-words">{t("paper.status.words", { count: counts.words })}</span>
        <span data-testid="paper-characters">{t("paper.status.characters", { count: counts.characters })}</span>
        <span data-testid="paper-pages">
          {kind === "slides"
            ? t("paper.status.slides", { count: slides.length })
            : t("paper.status.pages", { count: 1 })}
        </span>
        <span className="ml-auto tabular-nums" data-testid="paper-status-zoom">
          {Math.round(zoom * 100)}%
        </span>
      </footer>

      {presenting !== null && (
        <Presenter
          slides={slides}
          start={Math.min(presenting, Math.max(0, slides.length - 1))}
          onClose={(at) => {
            setPresenting(null);
            goToSlide(at);
          }}
        />
      )}

      <PageSetupDialog open={setup} onOpenChange={setSetup} page={page} onApply={applyPage} />
      <ShortcutsDialog open={shortcuts} onOpenChange={setShortcuts} />
      {pageMenu !== null && shownMenu !== null && (
        <PageMenu at={pageMenu} label={shownMenu.label} sections={shownMenu.sections} onClose={() => setPageMenu(null)} />
      )}

      <NameDialog
        open={renaming}
        onOpenChange={setRenaming}
        title={t("office.md.renameTitle")}
        submit={t("office.md.rename")}
        initial={entry.name.slice(0, entry.name.length - ext.length)}
        onSubmit={async (name) => {
          const file = name.toLowerCase().endsWith(ext) ? name : `${name}${ext}`;
          const moved = await cloud.move(entry.path, joinPath(folder, file));
          setEntry(moved);
        }}
      />
      <span hidden data-locale={locale} />
    </div>
  );
}
