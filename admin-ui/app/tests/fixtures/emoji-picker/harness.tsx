/* Harness page for tests/emoji-picker.browser.ts: the real Markdown field
 * with the shared emoji button beside it, filled the way Chat's composer
 * fills it, and a second button drawn like a reaction pill's. */

import * as React from "react";
import { createRoot } from "react-dom/client";
import { MarkdownField } from "@/components/markdown-field";
import type { MentionFieldHandle } from "@/components/mention-field";
import { EmojiButton } from "@/emoji/emoji-button";
import { insertAtCaret } from "@/emoji/insert";
import "@/styles/index.css";

declare global {
  interface Window {
    __reactions: string[];
  }
}

function Harness(): React.ReactNode {
  const [text, setText] = React.useState("");
  const area = React.useRef<MentionFieldHandle>(null);
  return (
    <div className="mx-auto flex w-full max-w-2xl flex-col gap-3 p-4 pt-[26rem]">
      <div data-testid="composer" className="flex items-end gap-1">
        <MarkdownField
          ref={area}
          rows={1}
          value={text}
          names={new Map()}
          placeholder="Message"
          aria-label="Message"
          className="min-h-9 flex-1 text-[14.5px]"
          onChange={setText}
        />
        <EmojiButton onPick={(emoji) => insertAtCaret(area.current, text, emoji, setText)} returnFocus={() => area.current?.focus()} />
      </div>
      <EmojiButton
        label="More reactions"
        side="bottom"
        onPick={(emoji) => window.__reactions.push(emoji)}
        render={<button type="button" data-testid="react" className="size-6 rounded-full border border-line" />}
      />
    </div>
  );
}

window.__reactions = [];
const container = document.getElementById("root");
if (container === null) throw new Error("#root is missing from harness");
createRoot(container).render(<Harness />);
