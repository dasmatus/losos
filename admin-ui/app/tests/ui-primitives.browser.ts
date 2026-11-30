/* Checks for the two shadcn base primitives added to the SPA (Trace and
 * CodeBlock) and their highlight.js-backed hook.
 *
 *   bun tests/ui-primitives.browser.ts
 *
 * Module-level rather than driven through dist/: the point here is the exported
 * API, the defensive markup the components render (dir="ltr", focusable
 * content, no inline style attribute under `style-src 'self'`), and the
 * highlighter's line splitting, aliases and ANSI mapping. The browser flows
 * that consume these parts live in the screens that import them. */

import React from "react";
import { renderToStaticMarkup } from "react-dom/server";

import assert from "./assert.ts";
import * as trace from "../src/components/ui/trace.tsx";
import * as codeBlock from "../src/components/ui/code-block.tsx";
import { highlightLines, highlightCode, isSupportedLanguage } from "../src/lib/highlighter.tsx";
import { useHighlightedCode } from "../src/hooks/use-highlighted-code.ts";

const TRACE_EXPORTS = [
  "Trace",
  "TraceLine",
  "TraceIcon",
  "TraceTitle",
  "TraceDescription",
  "TraceCollapsible",
  "TraceCollapsibleTrigger",
  "TraceCollapsibleContent",
];
const CODE_BLOCK_EXPORTS = [
  "CodeBlock",
  "CodeBlockHeader",
  "CodeBlockTitle",
  "CodeBlockActions",
  "CodeBlockCopyButton",
  "CodeBlockContent",
  "CodeBlockLine",
  "CodeBlockFooter",
];

assert.deepEqual(Object.keys(trace).sort(), [...TRACE_EXPORTS].sort(), "Trace exports");
assert.deepEqual(Object.keys(codeBlock).sort(), [...CODE_BLOCK_EXPORTS].sort(), "CodeBlock exports");
assert.equal(typeof useHighlightedCode, "function", "useHighlightedCode is exported");

assert.ok(isSupportedLanguage("typescript") && isSupportedLanguage("ts"), "ts alias");
assert.ok(isSupportedLanguage("sh") && isSupportedLanguage("yml") && isSupportedLanguage("ansi"), "aliases and ansi");
assert.ok(!isSupportedLanguage("not-a-language"), "unknown language is not listed");

const js = highlightLines("const answer = 42\n", "js");
assert.ok(js !== null && js.length === 1, "one node per non-empty line, trailing newline ignored");
assert.match(JSON.stringify(js), /hljs-keyword/, "highlight.js token classes");
assert.equal(await highlightCode("x", "nope"), null, "highlightCode is async and returns null for unknown languages");

const ansi = highlightLines("\u001b[31mred\u001b[39m plain", "ansi");
assert.ok(ansi !== null && ansi.length === 1, "ansi line");
const ansiHtml = renderToStaticMarkup(React.createElement("span", null, ansi));
assert.match(ansiHtml, /class="text-crit"/, "ansi red maps to a LosOS token class");
assert.doesNotMatch(ansiHtml, /style=/, "no inline style in ANSI output");
assert.equal(highlightLines("\u001b[31mred\nstill red", "ansi")?.length, 2, "ansi colours do not need state across lines");

const block = renderToStaticMarkup(
  React.createElement(
    codeBlock.CodeBlock,
    { variant: "destructive", size: "sm" },
    React.createElement(
      codeBlock.CodeBlockHeader,
      null,
      React.createElement(codeBlock.CodeBlockTitle, null, "out.txt"),
    ),
    React.createElement(
      codeBlock.CodeBlockContent,
      { lineNumbers: true, startLine: 5, wrap: true },
      "first\nsecond\n",
    ),
    React.createElement(codeBlock.CodeBlockFooter, null, "done"),
  ),
);
assert.match(block, /dir="ltr"/, "code reads left to right");
assert.match(block, /tabindex="0"/, "content is focusable by default");
assert.match(block, /data-numbered="true"/, "line numbers on");
assert.match(block, /data-wrap="true"/, "wrap on");
assert.match(block, /data-variant="destructive"/, "destructive variant");
assert.match(block, /counter\(line\)/, "numbers come from CSS counters, not copied text");
assert.doesNotMatch(block, /style=/, "no inline style attribute under style-src 'self'");

const copy = renderToStaticMarkup(React.createElement(codeBlock.CodeBlockCopyButton, { value: "hi" }));
assert.match(copy, /aria-label="Copy"/, "copy button label");
assert.match(copy, /data-slot="code-block-copy-button"/, "copy button slot");

const line = renderToStaticMarkup(
  React.createElement(codeBlock.CodeBlockLine, { variant: "added" }, "+added"),
);
assert.match(line, /data-variant="added"/, "diff variant marker");
assert.match(line, /after:content-\[.*\+.*\]/, "diff marker is a pseudo-element, not copied text");

const running = renderToStaticMarkup(
  React.createElement(
    trace.Trace,
    null,
    React.createElement(
      trace.TraceLine,
      { status: "running" },
      React.createElement(trace.TraceIcon, null, "•"),
      React.createElement(trace.TraceTitle, null, "Building"),
      React.createElement(trace.TraceDescription, null, "2s"),
    ),
  ),
);
assert.match(running, /data-status="running"/, "status attribute");
assert.match(running, /animate-breathe/, "running title animates without the shimmer utility");
assert.match(running, /aria-hidden="true"/, "icon is decorative");
assert.doesNotMatch(running, /style=/, "no inline style attribute in a trace row");

console.log(`ui primitives: ${TRACE_EXPORTS.length + CODE_BLOCK_EXPORTS.length} exports, highlighting, ANSI and CSP-safe markup OK`);
