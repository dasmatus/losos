/* Putting a picked emoji into a text field where its caret is, replacing
 * any selection, with the caret landing after the emoji. Chat's composer
 * and the picker's browser check share it. */

export interface CaretField {
  readonly selectionStart: number;
  readonly selectionEnd: number;
  setSelectionRange(start: number, end: number): void;
}

export function insertAtCaret(field: CaretField | null, text: string, emoji: string, setText: (next: string) => void): void {
  const start = Math.min(field?.selectionStart ?? text.length, text.length);
  const end = Math.max(start, Math.min(field?.selectionEnd ?? start, text.length));
  setText(text.slice(0, start) + emoji + text.slice(end));
  requestAnimationFrame(() => field?.setSelectionRange(start + emoji.length, start + emoji.length));
}
