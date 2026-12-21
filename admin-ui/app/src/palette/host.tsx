import * as React from "react";
// Named here so sign-out wipes the conversation names on every page.
import "@/lib/conversations";
import { closePalette, isPaletteColon, isPaletteModK, isPaletteShortcut, openPalette, paletteState, subscribePalette } from "./store";

/* The command palette (./command-palette.tsx): its own chunk, fetched the
 * first time Ctrl/Cmd+Shift+P, Ctrl/Cmd+K, a colon or the sidebar's search
 * button opens it. */
const CommandPalette = React.lazy(() => import("./command-palette"));

/* The palette on a page: the three ways in from the keyboard, and the palette
 * itself once something has opened it. The admin page and LosOS Cloud
 * (src/cloud/app.tsx) each hold one, so the keys work on every page the
 * sidebar's search button is on; before, LosOS Cloud and the documents
 * opened from it drew the button and answered neither key.
 *
 * Ctrl/Cmd+Shift+P or Ctrl/Cmd+K from anywhere on the page, or a colon
 * typed outside a text field. A key some field has already handled (a code
 * editor's own binding) is left to it. The listener is on the capture phase
 * of the window, so an editor that stops a key on its way up (a document's
 * own Ctrl+Shift+P) cannot swallow the chord before the page sees it;
 * whether it was handled is read after, on the bubble side, for the colon.
 *
 * Ctrl/Cmd+K (isPaletteModK) also works inside a plain input, textarea or
 * select, but yields — nothing opened, nothing preventDefaulted — in two
 * cases: the key is aimed at a rich-text or code editor that binds it for
 * links (contenteditable, ProseMirror, CodeMirror; Office's Paper and
 * Markdown both insert a link on Ctrl/Cmd+K), or the page is the LosOS Repos
 * issues tracker, which binds Ctrl/Cmd+K for its own "Find anything"
 * palette (src/repos/tracker/screen.tsx). Ctrl/Cmd+Shift+P is unaffected. */
export function PaletteHost({ enabled }: { enabled: boolean }) {
  const open = React.useSyncExternalStore(subscribePalette, () => paletteState().open, () => false);
  // Once fetched, the palette stays mounted so it can close the way it opened.
  const [loaded, setLoaded] = React.useState(false);
  React.useEffect(() => {
    if (open) setLoaded(true);
  }, [open]);

  React.useEffect(() => {
    if (!enabled) {
      closePalette();
      return;
    }
    const onChord = (event: KeyboardEvent): void => {
      if (event.defaultPrevented) return;
      if (isPaletteShortcut(event)) {
        event.preventDefault();
        event.stopPropagation();
        togglePalette();
        return;
      }
      if (!isPaletteModK(event)) return;
      // Ctrl+K / Cmd+K: two yields, the key is left to whoever binds it.
      if (inLinkEditor(event.target) || onIssuesTracker()) return;
      event.preventDefault();
      event.stopPropagation();
      togglePalette();
    };
    const onColon = (event: KeyboardEvent): void => {
      if (event.defaultPrevented || paletteState().open || !isPaletteColon(event)) return;
      event.preventDefault();
      openPalette();
    };
    window.addEventListener("keydown", onChord, true);
    window.addEventListener("keydown", onColon);
    return () => {
      window.removeEventListener("keydown", onChord, true);
      window.removeEventListener("keydown", onColon);
    };
  }, [enabled]);

  if (!enabled || !loaded) return null;
  return (
    <React.Suspense fallback={null}>
      <CommandPalette />
    </React.Suspense>
  );
}

function togglePalette(): void {
  if (paletteState().open) closePalette();
  else openPalette();
}

/* Ctrl/Cmd+K is "insert link" inside a rich-text or code editor, so
 * inside one the key is left to it: a contenteditable, ProseMirror
 * (.ProseMirror), CodeMirror (.cm-editor or .cm-content), or the Office
 * editors that hold them. A plain <input>, <textarea> or <select> is not
 * a yield. */
const LINK_EDITOR = ".ProseMirror, .cm-editor, .cm-content";
function inLinkEditor(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  if (target instanceof HTMLElement && target.isContentEditable) return true;
  return target.closest(LINK_EDITOR) !== null;
}

/* The LosOS Repos issues tracker (/repos/issues/…, src/repos/tracker/) binds
 * Ctrl/Cmd+K to its own issue palette ("Find anything"), so on its routes
 * the chord is left to it; unified search keeps its other ways in. */
const ISSUES_ROOT = "/repos/issues";
function onIssuesTracker(): boolean {
  const path = window.location.pathname.replace(/\/+$/, "");
  if (path === ISSUES_ROOT || path.startsWith(`${ISSUES_ROOT}/`)) return true;
  // A repository's issues route redirects to the tracker under /git/issues.
  return /^\/git\/[^/]+\/[^/]+\/issues$/.test(path);
}

/** The chord inside a same-origin frame (the Office editor): keys pressed
 *  in a frame go to its own window and never reach the page's, so a person
 *  typing in a document could not open the palette. Returns the undo; a
 *  frame of another origin is left alone. */
export function followFrameKeys(frame: HTMLIFrameElement): () => void {
  let target: Window | null = null;
  const onKey = (event: KeyboardEvent): void => {
    if (!isPaletteShortcut(event)) return;
    event.preventDefault();
    event.stopPropagation();
    if (paletteState().open) closePalette();
    else openPalette();
  };
  const attach = (): void => {
    detach();
    try {
      target = frame.contentWindow;
      target?.addEventListener("keydown", onKey, true);
    } catch {
      target = null;
    }
  };
  const detach = (): void => {
    try {
      target?.removeEventListener("keydown", onKey, true);
    } catch {
      /* gone with its document */
    }
    target = null;
  };
  frame.addEventListener("load", attach);
  attach();
  return () => {
    frame.removeEventListener("load", attach);
    detach();
  };
}
