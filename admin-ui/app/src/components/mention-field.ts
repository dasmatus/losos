import type * as React from "react";

/** What the @ list (mention-picker.tsx) needs of a field that is no
 *  textarea, such as markdown-field.tsx: the same value, caret and focus. */
export interface MentionFieldHandle {
  readonly node: HTMLDivElement;
  value: string;
  selectionStart: number;
  selectionEnd: number;
  setSelectionRange(start: number, end: number): void;
  focus(): void;
  blur(): void;
  getBoundingClientRect(): DOMRect;
  setAttribute(name: string, value: string): void;
  removeAttribute(name: string): void;
}

/** What such a field takes. */
export interface MentionFieldProps {
  value: string;
  onChange: (value: string) => void;
  onKeyDown?: (event: React.KeyboardEvent<HTMLDivElement>) => void;
  onSelect?: () => void;
  onBlur?: () => void;
  onPaste?: (event: React.ClipboardEvent<HTMLDivElement>) => void;
  names?: ReadonlyMap<string, string>;
  placeholder?: string;
  "aria-label"?: string;
  rows?: number;
  autoFocus?: boolean;
  disabled?: boolean;
  className?: string;
}
