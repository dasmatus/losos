/* The canvas's keys and the clipboard, while nothing else has the keyboard.
 * V picks, H is the hand, T a text card, N a note, R a shape, G a group, L a
 * link; Delete, Ctrl+Z, Ctrl+Shift+Z or Ctrl+Y, Ctrl+A, Ctrl+C, Ctrl+X,
 * Ctrl+V, Ctrl+D, Ctrl+G and Ctrl+Shift+G; the arrows nudge; Enter types;
 * Shift+1 fits the diagram, Shift+2 the selection, Shift+0 is 100 %;
 * Ctrl+S saves. Space held pans. */

import * as React from "react";
import { ops } from "../ops";
import { type Arm, store } from "../store";

function busy(el: EventTarget | null): boolean {
  return !!(el as Element | null)?.closest?.("input, textarea, select, [contenteditable], dialog, [role=dialog], [role=menu], [data-quick-popup]");
}

function tools(key: string): Arm | "select" | "hand" | null {
  const map: Record<string, Arm | "select" | "hand"> = {
    v: "select",
    h: "hand",
    t: { kind: "text" },
    n: { kind: "note" },
    r: { kind: "shape", shape: "" },
    g: { kind: "group" },
    l: { kind: "link" },
  };
  return map[key] ?? null;
}

function onKey(e: KeyboardEvent, space: (down: boolean) => void): void {
  if (e.key === " " && !busy(e.target)) space(e.type === "keydown");
  if (e.type !== "keydown" || busy(e.target)) return;
  const s = store();
  const o = ops();
  const mod = e.ctrlKey || e.metaKey;
  const k = e.key.toLowerCase();
  const ids = s.ui.sel.nodes;
  const tool = !mod && !e.altKey && !e.shiftKey ? tools(k) : null;
  if (e.key === " ") e.preventDefault();
  else if (mod && k === "s") void o.files.saveQuick();
  else if (mod && k === "z") (e.shiftKey ? o.arrange.redo() : o.arrange.undo());
  else if (mod && k === "y") o.arrange.redo();
  else if (mod && k === "a") o.cards.selectAll();
  else if (mod && k === "d") o.arrange.duplicate();
  else if (mod && k === "g") (e.shiftKey ? o.arrange.ungroup(ids) : o.arrange.group(ids));
  else if (e.key === "Delete" || e.key === "Backspace") o.arrange.remove();
  else if (e.key === "Escape") (s.ui.arm ? o.cards.arm(null) : o.cards.clear());
  else if (e.key === "Enter" && ids.length === 1) o.cards.edit("node", ids[0]!);
  else if (e.key.startsWith("Arrow") && !e.defaultPrevented && ids.length > 0) {
    const step = e.shiftKey ? 10 : 1;
    const dx = e.key === "ArrowLeft" ? -step : e.key === "ArrowRight" ? step : 0;
    const dy = e.key === "ArrowUp" ? -step : e.key === "ArrowDown" ? step : 0;
    o.arrange.move(ids, dx, dy, o.arrange.gesture());
  } else if (e.shiftKey && e.code === "Digit1") s.fit();
  else if (e.shiftKey && e.code === "Digit2" && ids.length > 0) s.fit(ids);
  else if (e.shiftKey && e.code === "Digit0") s.camera.actualSize();
  else if (tool === "select" || tool === "hand") o.cards.tool(tool);
  else if (tool) o.cards.arm(tool);
  else return;
  e.preventDefault();
}

/** Installs the keys; `space` hears Space go down and up. */
export function useCanvasKeys(space: (down: boolean) => void): void {
  React.useEffect(() => {
    const key = (e: KeyboardEvent) => onKey(e, space);
    const copy = (e: ClipboardEvent) => {
      if (busy(document.activeElement) || window.getSelection()?.toString()) return;
      const sel = store().ui.sel;
      const text = ops().arrange.copy(sel.nodes);
      if (!text) return;
      e.clipboardData?.setData("text/plain", text);
      e.preventDefault();
      if (e.type === "cut") ops().arrange.remove(sel);
    };
    const paste = (e: ClipboardEvent) => {
      if (busy(document.activeElement)) return;
      const text = e.clipboardData?.getData("text/plain") ?? "";
      if (!text) return;
      e.preventDefault();
      const c = store().camera.centre();
      ops().arrange.paste(text, c.x, c.y);
    };
    window.addEventListener("keydown", key);
    window.addEventListener("keyup", key);
    document.addEventListener("copy", copy);
    document.addEventListener("cut", copy);
    document.addEventListener("paste", paste);
    return () => {
      window.removeEventListener("keydown", key);
      window.removeEventListener("keyup", key);
      document.removeEventListener("copy", copy);
      document.removeEventListener("cut", copy);
      document.removeEventListener("paste", paste);
    };
  }, [space]);
}
