import * as React from "react";
import type { Voice } from "@/components/input-bar/use-voice";
import { fileMarkdown, sendIssueFile } from "./files";

/** What an input bar in an issue does with a file and with a recording: it
 *  goes to the project, and `write` gets the Markdown that shows it. */
export function useIssueFiles(project: string, write: (markdown: string) => void): { onFile: (file: File) => Promise<void>; send: (voice: Voice) => Promise<string> } {
  const latest = React.useRef(write);
  latest.current = write;
  const send = async (file: Blob, name: string): Promise<string> => {
    const sent = await sendIssueFile(project, file, name);
    return fileMarkdown(sent.name, sent.address);
  };
  return {
    onFile: async (file) => latest.current(await send(file, file.name)),
    send: (voice) => send(voice.blob, voice.name),
  };
}

/** `text` with `markdown` on a line of its own after it. */
export function withLine(text: string, markdown: string): string {
  return text.trim() === "" ? markdown : `${text.trimEnd()}\n${markdown}`;
}
