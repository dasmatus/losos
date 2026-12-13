/* Harness page: real chat composer field and message renderer for browser checks. */

import * as React from "react";
import { createRoot } from "react-dom/client";
import { MemoryRouter } from "react-router-dom";
import { MarkdownText } from "@/chat/markdown-body";
import { MarkdownField } from "@/components/markdown-field";
import type { MentionFieldHandle } from "@/components/mention-field";
import { useMentions } from "@/components/mention-picker";
import "@/styles/index.css";

declare global {
  interface Window {
    __sent: string[];
  }
}

const ME = "@me:box";
const NAMES: ReadonlyMap<string, string> = new Map([
  ["@me:box", "Me"],
  ["@eva:box", "Eva"],
  ["@jan:box", "Jan"],
]);

function Harness(): React.ReactNode {
  const [text, setText] = React.useState("");
  const [sent, setSent] = React.useState<string[]>([]);
  const area = React.useRef<MentionFieldHandle>(null);
  const mentions = useMentions(area, setText);

  const send = (): void => {
    const body = text.trim();
    if (body === "") return;
    window.__sent = [...(window.__sent ?? []), body];
    setSent((current) => [...current, body]);
    setText("");
    area.current?.focus();
  };

  return (
    <div className="mx-auto flex w-full max-w-2xl flex-col gap-3 p-4">
      <div data-testid="sent" className="flex flex-col gap-2">
        {sent.map((m, i) => (
          <div key={i} className="min-w-0 flex-1 rounded-control bg-sunk px-3 py-2">
            <MarkdownText text={m} me={ME} names={NAMES} />
          </div>
        ))}
      </div>
      <div data-testid="composer" className="flex items-end gap-1">
        <MarkdownField
          ref={area}
          rows={1}
          value={text}
          names={NAMES}
          placeholder="Message"
          aria-label="Message"
          className="max-h-[33vh] min-h-9 flex-1 text-[14.5px] leading-snug"
          onChange={(next) => {
            setText(next);
            mentions.sync();
          }}
          onSelect={mentions.sync}
          onKeyDown={(event) => {
            if (mentions.onKeyDown(event)) {
              event.preventDefault();
              return;
            }
            if (event.key === "Enter" && !event.shiftKey && !event.nativeEvent.isComposing) {
              event.preventDefault();
              send();
            }
          }}
        />
        {mentions.picker}
      </div>
    </div>
  );
}

window.__sent = [];
const container = document.getElementById("root");
if (container === null) throw new Error("#root is missing from harness");
createRoot(container).render(
  <MemoryRouter>
    <Harness />
  </MemoryRouter>,
);
