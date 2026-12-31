/* The keys of a presentation, the same in both of its windows. */

export interface Moves {
  by: (slides: number) => void;
  first: () => void;
  last: () => void;
  notes: () => void;
  split: () => void;
  end: () => void;
}

/** Does what `key` says. False for a key that means nothing here. */
export function pressed(key: string, moves: Moves): boolean {
  switch (key) {
    case "ArrowRight":
    case "ArrowDown":
    case "PageDown":
    case " ":
    case "Enter":
      moves.by(1);
      return true;
    case "ArrowLeft":
    case "ArrowUp":
    case "PageUp":
    case "Backspace":
      moves.by(-1);
      return true;
    case "Home":
      moves.first();
      return true;
    case "End":
      moves.last();
      return true;
    case "n":
    case "N":
      moves.notes();
      return true;
    case "p":
    case "P":
      moves.split();
      return true;
    case "Escape":
      moves.end();
      return true;
    default:
      return false;
  }
}

/** Listens on `view` for as long as the presentation has it. A button
 * with the focus keeps Enter and Space for itself. */
export function listen(view: Window, moves: () => Moves): () => void {
  const onKey = (e: KeyboardEvent) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const onButton = (e.target as Element | null)?.closest?.("button[data-present-button]") != null;
    if (onButton && (e.key === " " || e.key === "Enter")) return;
    if (!pressed(e.key, moves())) return;
    e.preventDefault();
    e.stopPropagation();
  };
  view.addEventListener("keydown", onKey, true);
  return () => view.removeEventListener("keydown", onKey, true);
}
