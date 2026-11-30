import * as React from "react";

import { cn } from "@/lib/utils";
import { highlight } from "@/notes/highlight";

/* Highlighting for code blocks, on the highlight.js core this app already
 * ships (src/notes/highlight.ts) rather than a new Shiki dependency.
 *
 * Shiki's docs hook writes each token's colour through a React style prop;
 * that is a CSSOM write and allowed, but it also needs a new dependency and
 * a grammar list duplicated from here, and its per-line grammar state has no
 * counterpart in highlight.js. highlight.js emits hljs-* classes instead,
 * which code-block.tsx paints with Tailwind descendants from the same palette
 * it uses for a note's fenced code. No inline style, no injected stylesheet.
 *
 * Trade-offs against the docs: colouring is line-local (a block comment or a
 * multi-line template string is coloured per line, not as one token), and
 * "ansi" is parsed here rather than by Shiki's ANSI grammar. Only the 16
 * standard/bright foreground colours and the common SGR style bits are mapped;
 * 256-colour and truecolor sequences are ignored. An unsupported language
 * falls back to plain text. */

const LANGUAGES = new Set([
  "bash",
  "c",
  "cpp",
  "csharp",
  "css",
  "diff",
  "dockerfile",
  "go",
  "ini",
  "java",
  "javascript",
  "json",
  "kotlin",
  "lua",
  "makefile",
  "markdown",
  "nix",
  "php",
  "python",
  "ruby",
  "rust",
  "shell",
  "sql",
  "swift",
  "typescript",
  "xml",
  "yaml",
]);

const ALIASES: Record<string, string> = {
  js: "javascript",
  jsx: "javascript",
  mjs: "javascript",
  cjs: "javascript",
  ts: "typescript",
  tsx: "typescript",
  md: "markdown",
  py: "python",
  sh: "bash",
  shell: "bash",
  zsh: "bash",
  shellscript: "bash",
  console: "shell",
  yml: "yaml",
  html: "xml",
  htm: "xml",
  svg: "xml",
  toml: "ini",
  cs: "csharp",
  "c++": "cpp",
  docker: "dockerfile",
};

const FG: Record<number, string> = {
  30: "text-faint",
  31: "text-crit",
  32: "text-ok",
  33: "text-warn",
  34: "text-(--person-blue)",
  35: "text-(--person-violet)",
  36: "text-accent",
  37: "text-ink",
  90: "text-faint",
  91: "text-crit",
  92: "text-ok",
  93: "text-warn",
  94: "text-(--person-blue)",
  95: "text-(--person-violet)",
  96: "text-accent",
  97: "text-ink",
};

interface AnsiState {
  fg?: string;
  bold: boolean;
  dim: boolean;
  italic: boolean;
  underline: boolean;
}

const ANSI: AnsiState = {
  fg: undefined,
  bold: false,
  dim: false,
  italic: false,
  underline: false,
};

function ansiClasses(state: AnsiState): string {
  return cn(
    state.fg,
    state.bold && "font-semibold",
    state.dim && "opacity-60",
    state.italic && "italic",
    state.underline && "underline",
  );
}

/* One line of terminal output as React nodes. SGR codes are interpreted
 * left to right; ANSI colours reset at the line end, as the docs say. */
function ansiLine(line: string): React.ReactNode {
  const parts: React.ReactNode[] = [];
  let state: AnsiState = { ...ANSI };
  let last = 0;
  let key = 0;

  const push = (text: string) => {
    if (text === "") return;
    const classes = ansiClasses(state);
    parts.push(
      classes === ""
        ? text
        : (
            <span key={key++} className={classes}>
              {text}
            </span>
          ),
    );
  };

  const pattern = /\u001b\[([0-9;]*)m/g;
  let match: RegExpExecArray | null;
  while ((match = pattern.exec(line)) !== null) {
    push(line.slice(last, match.index));
    const raw = match[1] ?? "";
    const params = raw === "" ? [0] : raw.split(";").map((part) => Number(part));

    for (let i = 0; i < params.length; i += 1) {
      const code = params[i] ?? 0;
      if (code === 38 || code === 48) {
        // Extended colour: 5;n or 2;r;g;b. Not in the palette, so skip it.
        const mode = params[i + 1];
        i += mode === 5 ? 2 : mode === 2 ? 4 : 1;
      } else if (code === 0) {
        state = { ...ANSI };
      } else if (code === 1) {
        state = { ...state, bold: true };
      } else if (code === 2) {
        state = { ...state, dim: true };
      } else if (code === 3) {
        state = { ...state, italic: true };
      } else if (code === 4) {
        state = { ...state, underline: true };
      } else if (code === 22) {
        state = { ...state, bold: false, dim: false };
      } else if (code === 23) {
        state = { ...state, italic: false };
      } else if (code === 24) {
        state = { ...state, underline: false };
      } else if (code === 39) {
        state = { ...state, fg: undefined };
      } else if (FG[code] !== undefined) {
        state = { ...state, fg: FG[code] };
      }
    }

    last = pattern.lastIndex;
  }
  push(line.slice(last));
  return parts;
}

function resolve(language: string): string | null {
  const name = language.trim().toLowerCase();
  if (name === "ansi") return name;
  const resolved = ALIASES[name] ?? name;
  return LANGUAGES.has(resolved) ? resolved : null;
}

/** One React node per line, or null for a language that is not listed.
 *  A trailing newline is ignored, as in the docs' hook. */
export function highlightLines(code: string, language: string): React.ReactNode[] | null {
  const lang = resolve(language);
  if (!lang) return null;

  const text = code.endsWith("\n") ? code.slice(0, -1) : code;
  return text.split("\n").map((line, index) => {
    if (line === "") return "\n";
    if (lang === "ansi") {
      return (
        <span key={index}>
          {ansiLine(line)}
        </span>
      );
    }
    // highlight.js escapes the input itself; only its own hljs-* spans enter
    // the DOM. The token classes are painted in code-block.tsx.
    return <span key={index} dangerouslySetInnerHTML={{ __html: highlight(line, lang) }} />;
  });
}

/** Docs parity: async, and null for an unsupported language. The hook calls
 *  highlightLines directly because this highlighter is synchronous. */
export async function highlightCode(
  code: string,
  language: string,
): Promise<React.ReactNode[] | null> {
  return highlightLines(code, language);
}

export function isSupportedLanguage(language: string): boolean {
  return resolve(language) !== null;
}
