import * as React from "react";

import { highlightLines } from "@/lib/highlighter";

/* shadcn's useHighlightedCode, on the highlight.js highlighter this app
 * already has. Returns one React node per line for CodeBlockLine: highlighted
 * spans for a listed language (and aliases, and "ansi"), plain strings until
 * there is code to colour and for a language that is not listed.
 *
 * Unlike the docs' Shiki hook this is synchronous, so there is no first pass
 * of plain lines to wait for; useMemo keeps the same nodes between renders
 * while the last line of a stream is still being written. */

export function useHighlightedCode(code: string, language: string): React.ReactNode[] {
  return React.useMemo(() => {
    const lines = highlightLines(code, language);
    if (lines) return lines;

    const text = code.endsWith("\n") ? code.slice(0, -1) : code;
    return text.split("\n");
  }, [code, language]);
}
