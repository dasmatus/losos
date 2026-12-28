import * as React from "react";
import { closePalette, isPaletteColon, isPaletteModK, isPaletteShortcut, openPalette, paletteState } from "./store";

/* The palette's keys on a page.
 *
 * Ctrl/Cmd+Shift+P or Ctrl/Cmd+K from anywhere on the page, or a colon
 * typed outside a text field. A key some field has already handled (a code
 * editor's own binding) is left to it. The listener is on the capture phase
 * of the window, so an editor that stops a key on its way up (a document's
 * own Ctrl+Shift+P) cannot swallow the chord before the page sees it;
 * whether it was handled is read after, on the bubble side, for the colon.
 *
 * Ctrl/Cmd+K (isPaletteModK) also works inside a plain input, textarea or
 * select, but yields — nothing opened, nothing preventDefaulted — when the
 * key is aimed at a rich-text or code editor that binds it for links
 * (contenteditable, ProseMirror, CodeMirror; Office's Paper and Markdown
 * both insert a link on Ctrl/Cmd+K). Ctrl/Cmd+Shift+P is unaffected. */
export function usePaletteKeys(enabled: boolean): void {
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
      if (inLinkEditor(event.target)) return;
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
enum Editor {
  Links = ".ProseMirror, .cm-editor, .cm-content",
}

function inLinkEditor(target: EventTarget | null): boolean {
  if (!(target instanceof Element)) return false;
  if (target instanceof HTMLElement && target.isContentEditable) return true;
  return target.closest(Editor.Links) !== null;
}
