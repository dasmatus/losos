import type { MentionFieldHandle } from "@/components/mention-field";
import { queryAt } from "@/lib/mentions";

/* The text boxes the @ list (mention-picker.tsx) works in: a textarea, an
 * input, or an editor that answers like a textarea. */

type NativeField = HTMLTextAreaElement | HTMLInputElement;
export type MentionTarget = NativeField | MentionFieldHandle;

function isHandle(el: MentionTarget): el is MentionFieldHandle {
  return "node" in el;
}

export function fieldValue(el: MentionTarget): string {
  return el.value;
}

export function fieldCaret(el: MentionTarget): number {
  return el.selectionStart ?? el.value.length;
}

export function fieldBox(el: MentionTarget): DOMRect {
  return el.getBoundingClientRect();
}

export function fieldAria(el: MentionTarget): NativeField | HTMLDivElement {
  return isHandle(el) ? el.node : el;
}

/** The @ query just before the caret, if any. */
export function queryIn(el: MentionTarget): { start: number; q: string } | null {
  const caret = fieldCaret(el);
  return (el.selectionEnd ?? caret) === caret ? queryAt(fieldValue(el), caret) : null;
}
