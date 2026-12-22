/* A room's last message as one line in the room list, with its inline
 * Markdown drawn (bold, italic, struck, code, link text) rather than shown
 * as asterisks. Block marks (headings, quotes, list bullets) are dropped and
 * the lines are joined, so the line stays one line. */

import type * as React from "react";
import { Masked } from "@/components/details";

enum Style {
  Bold = "bold",
  Italic = "italic",
  Struck = "struck",
  Code = "code",
  Plain = "plain",
}

interface Run {
  text: string;
  style: Style;
}

/** Drops each line's block mark and joins the lines with a space. */
function flatten(text: string): string {
  return text
    .split("\n")
    .map((row) => row.replace(/^\s{0,3}(?:#{1,6}\s+|>\s?|[-*+]\s+(?:\[[ xX]\]\s+)?|\d+[.)]\s+)/u, "").trim())
    .filter((row) => row !== "" && !/^(?:[-*_]\s*){3,}$/u.test(row) && !/^`{3,}/u.test(row))
    .join(" ");
}

/** Splits one line into styled runs; a link keeps only its text. */
function runsOf(text: string): Run[] {
  const pattern = /`([^`]+)`|\*\*(.+?)\*\*|__(.+?)__|~~(.+?)~~|\*([^*\s][^*]*?)\*|(?<![\w])_([^_\s][^_]*?)_(?![\w])|!?\[([^\]]*)\]\([^)]*\)/gu;
  const runs: Run[] = [];
  let last = 0;
  for (const found of text.matchAll(pattern)) {
    const start = found.index;
    if (start > last) runs.push({ text: text.slice(last, start), style: Style.Plain });
    const [, code, bold, boldUnder, struck, italic, italicUnder, link] = found;
    if (code !== undefined) runs.push({ text: code, style: Style.Code });
    else if (bold !== undefined || boldUnder !== undefined) runs.push({ text: bold ?? boldUnder ?? "", style: Style.Bold });
    else if (struck !== undefined) runs.push({ text: struck, style: Style.Struck });
    else if (italic !== undefined || italicUnder !== undefined) runs.push({ text: italic ?? italicUnder ?? "", style: Style.Italic });
    else runs.push({ text: link ?? "", style: Style.Plain });
    last = start + found[0].length;
  }
  if (last < text.length) runs.push({ text: text.slice(last), style: Style.Plain });
  return runs;
}

/** One run, wrapped in the element its style asks for. */
function RunView({ run }: { run: Run }): React.ReactNode {
  const shown = <Masked text={run.text} still />;
  switch (run.style) {
    case Style.Bold:
      return <strong className="font-semibold text-ink">{shown}</strong>;
    case Style.Italic:
      return <em>{shown}</em>;
    case Style.Struck:
      return <s>{shown}</s>;
    case Style.Code:
      return <code className="rounded-sm bg-sunk px-1 font-mono text-[11.5px]">{shown}</code>;
    default:
      return shown;
  }
}

/** The preview line: a sender prefix, if any, then the message's runs. */
export function PreviewLine({ text }: { text: string }) {
  return (
    <>
      {runsOf(flatten(text)).map((run, index) => (
        <RunView key={index} run={run} />
      ))}
    </>
  );
}
