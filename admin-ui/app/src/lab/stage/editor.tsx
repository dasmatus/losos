/* Typing into a card, a group's label or an arrow's label, in place on the
 * canvas. A card takes Markdown, and @ offers people and files
 * (components/mention-picker.tsx); Esc or Ctrl+Enter ends it, as does a
 * click elsewhere. */

import * as React from "react";
import { useMentions } from "@/components/mention-picker";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";

export function TextEditor({ initial, onDone }: { initial: string; onDone: (text: string) => void }) {
  const t = useT();
  const [text, setText] = React.useState(initial);
  const done = React.useRef(false);
  const area = React.useRef<HTMLTextAreaElement>(null);
  const mentions = useMentions(area, setText);
  const finish = () => {
    if (done.current) return;
    done.current = true;
    onDone(text);
  };
  return (
    <>
      <textarea
        ref={area}
        className="dg-editor"
        autoFocus
        value={text}
        aria-label={t("dg.edit.text")}
        aria-autocomplete="list"
        onFocus={(e) => e.currentTarget.setSelectionRange(text.length, text.length)}
        onChange={(e) => {
          setText(e.target.value);
          mentions.sync();
        }}
        onSelect={mentions.sync}
        onBlur={finish}
        onKeyDown={(e) => {
          e.stopPropagation();
          if (mentions.onKeyDown(e)) {
            e.preventDefault();
            return;
          }
          if (e.key === "Escape" || (e.key === "Enter" && (e.ctrlKey || e.metaKey))) finish();
        }}
      />
      {mentions.picker}
    </>
  );
}

/** One line: an address, a group's label, an arrow's label. */
export function LineEditor({
  initial,
  label,
  centred,
  onDone,
}: {
  initial: string;
  label: string;
  centred?: boolean;
  onDone: (text: string) => void;
}) {
  const [text, setText] = React.useState(initial);
  const done = React.useRef(false);
  const finish = () => {
    if (done.current) return;
    done.current = true;
    onDone(text);
  };
  return (
    <input
      className={cn("dg-editor dg-editor-line", centred && "centred")}
      autoFocus
      value={text}
      aria-label={label}
      onChange={(e) => setText(e.target.value)}
      onBlur={finish}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter" || e.key === "Escape") finish();
      }}
    />
  );
}
