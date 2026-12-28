/* The code editor of one line on a page that also opens without one: a
 * plain box until the editor is here, and for good when it can't be fetched.
 * A box somebody is typing in is left alone until they are done. */

import * as React from "react";
import { cn } from "@/lib/utils";
import type { CodeLine, CodeLineProps } from "./code-line";
import { Input } from "./ui/input";

/** The editor, fetched once for every box. */
class Editor {
  static #here: typeof CodeLine | null = null;
  static get here() { return Editor.#here; }

  static async fetch(): Promise<typeof CodeLine> {
    Editor.#here ??= (await import("./code-line")).CodeLine;
    return Editor.#here;
  }
}

/** Fetches the editor before a box is drawn with it. */
export const expectCodeLine = (): void => void Editor.fetch().catch(() => undefined);

export function CodeLineSoon(props: CodeLineProps) {
  const [Line, setLine] = React.useState(() => Editor.here);
  const plain = React.useRef<HTMLInputElement>(null);

  React.useEffect(() => {
    if (Line !== null) return;
    let live = true;
    const show = (line: typeof CodeLine) => {
      if (live) setLine(() => line);
    };
    Editor.fetch().then(
      (line) => {
        const box = plain.current;
        if (box === null || document.activeElement !== box) show(line);
        else box.addEventListener("blur", () => show(line), { once: true });
      },
      () => undefined,
    );
    return () => {
      live = false;
    };
  }, [Line]);

  if (Line !== null) return <Line {...props} />;
  return <PlainLine {...props} box={plain} />;
}

/** The same keys and the same look, with no help. */
function PlainLine({ box, helper: _, label, field, invalid, value, onChange, onEnter, onEscape, onTab, onFocus, onBlur, className, ...rest }: CodeLineProps & { box: React.RefObject<HTMLInputElement | null> }) {
  const press = (event: React.KeyboardEvent<HTMLInputElement>) => {
    const leave = () => event.currentTarget.blur();
    if (event.key === "Enter") onEnter?.(leave);
    else if (event.key === "Escape" && onEscape !== undefined) onEscape(leave);
    else if (event.key === "Tab" && onTab !== undefined) onTab(event.shiftKey);
    else return;
    event.preventDefault();
  };
  return (
    <Input
      {...rest}
      ref={box}
      aria-label={label}
      aria-invalid={invalid}
      data-field={field}
      spellCheck={false}
      className={cn("text-[12.5px] focus-visible:ring-0", className)}
      value={value}
      onChange={(event) => onChange(event.target.value)}
      onKeyDown={press}
      onFocus={onFocus}
      onBlur={onBlur}
    />
  );
}
