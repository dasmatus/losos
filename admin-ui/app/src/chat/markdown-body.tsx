import * as React from "react";
import { Masked } from "@/components/details";
import { MentionChip } from "@/components/mention-chip";
import { isMentionHref, mentionSegments, type Mention } from "@/lib/mentions";
import { cn } from "@/lib/utils";
import { fencedLines, renderNote, type Resolver } from "@/notes/markdown";
import { useNotesReady } from "@/notes/note-view";
import { RichText } from "./message-body";
import "@/notes/note.css";
import "./markdown-body.css";

/* A chat message's body, rendered as Markdown through the Notes renderer,
 * with mentions as chips and private details masked. */

const ZWSP = "\u200B";
const SENTINEL_OPEN = "\uE000";
const SENTINEL_CLOSE = "\uE001";
const SENTINEL_RE = /\uE000(\d+)\uE001/g;

const PLAIN_CLASS = "text-[14.5px] leading-relaxed break-words whitespace-pre-wrap";
const CHAT_CLASS = "note-body chat-md text-[14.5px] leading-relaxed break-words";

const MARKDOWN_HINT = /[*_~`#>[\]|$=<\\]|^[-+]|^1\./m;

const ALLOWED_TAGS = new Set([
  "p",
  "br",
  "strong",
  "em",
  "del",
  "s",
  "u",
  "code",
  "pre",
  "span",
  "a",
  "ul",
  "ol",
  "li",
  "blockquote",
  "h1",
  "h2",
  "h3",
  "h4",
  "h5",
  "h6",
  "table",
  "thead",
  "tbody",
  "tr",
  "th",
  "td",
  "hr",
  "mark",
  "details",
  "summary",
  "aside",
  "div",
  "sup",
  "sub",
  "kbd",
  "abbr",
  "small",
  "input",
  "math",
  "semantics",
  "mrow",
  "mi",
  "mn",
  "mo",
  "mtext",
  "mspace",
  "msup",
  "msub",
  "msubsup",
  "mfrac",
  "msqrt",
  "mroot",
  "mover",
  "munder",
  "munderover",
  "mtable",
  "mtr",
  "mtd",
  "mstyle",
  "mpadded",
  "menclose",
  "annotation",
]);

const VOID_TAGS = new Set(["br", "hr", "input"]);
const MATH_NAMESPACE = "http://www.w3.org/1998/Math/MathML";

const CHAT_RESOLVER: Resolver = {
  note: () => null,
  file: () => null,
  href: () => "#",
};

export function hasMarkdownSyntax(text: string): boolean {
  return MARKDOWN_HINT.test(text);
}

function neutralizeSegment(text: string): string {
  return text.replace(/\[\[|\]\]|\[\^|%%/g, (match) => {
    if (match === "[[") return `[${ZWSP}[`;
    if (match === "]]") return `]${ZWSP}]`;
    if (match === "[^") return `[${ZWSP}^`;
    if (match === "%%") return `%${ZWSP}%`;
    return match;
  });
}

function findClosingTicks(text: string, ticks: string, from: number): number {
  let at = text.indexOf(ticks, from);
  while (at >= 0) {
    const before = text[at - 1];
    const after = text[at + ticks.length];
    if (before !== "`" && after !== "`") return at;
    at = text.indexOf(ticks, at + 1);
  }
  return -1;
}

function mapOutsideInlineCode(text: string, transform: (part: string) => string): string {
  let out = "";
  let plain = 0;
  let i = 0;
  while (i < text.length) {
    if (text[i] !== "`") {
      i += 1;
      continue;
    }
    let openEnd = i + 1;
    while (text[openEnd] === "`") openEnd += 1;
    const ticks = text.slice(i, openEnd);
    const close = findClosingTicks(text, ticks, openEnd);
    if (close < 0) {
      i = openEnd;
      continue;
    }
    out += transform(text.slice(plain, i));
    out += text.slice(i, close + ticks.length);
    i = close + ticks.length;
    plain = i;
  }
  return out + transform(text.slice(plain));
}

function mapOutsideCode(text: string, transform: (part: string) => string): string {
  const lines = text.split("\n");
  const fenced = fencedLines(lines);
  let out = "";
  let chunk = "";
  const flush = (): void => {
    if (chunk === "") return;
    out += mapOutsideInlineCode(chunk, transform);
    chunk = "";
  };
  for (let i = 0; i < lines.length; i += 1) {
    const line = lines[i] ?? "";
    const nl = i < lines.length - 1 ? "\n" : "";
    if (fenced[i] === true) {
      flush();
      out += line + nl;
    } else {
      chunk += line + nl;
    }
  }
  flush();
  return out;
}

export function neutralizeChatMarkdown(source: string): string {
  return mapOutsideCode(`\n${source}`, neutralizeSegment);
}

interface ConvertContext {
  mentions: readonly Mention[];
  me: string;
  names?: ReadonlyMap<string, string>;
  key: number;
}

function key(ctx: ConvertContext): string {
  const k = `k${ctx.key}`;
  ctx.key += 1;
  return k;
}

function renderText(text: string, ctx: ConvertContext): React.ReactNode[] {
  const out: React.ReactNode[] = [];
  let last = 0;
  SENTINEL_RE.lastIndex = 0;
  for (const match of text.matchAll(SENTINEL_RE)) {
    const at = match.index;
    const token = match[0];
    if (at > last) out.push(<Masked key={key(ctx)} text={text.slice(last, at)} />);
    const index = Number(match[1]);
    const original = ctx.mentions[index];
    if (original !== undefined) out.push(renderChip(original, ctx, key(ctx)));
    else out.push(<Masked key={key(ctx)} text={token} />);
    last = at + token.length;
  }
  if (last < text.length) out.push(<Masked key={key(ctx)} text={text.slice(last)} />);
  return out;
}

function renderChip(original: Mention, ctx: ConvertContext, k: string): React.ReactNode {
  let mention = original;
  if (original.kind === "person" && original.matrixId !== undefined && ctx.names !== undefined) {
    const label = ctx.names.get(original.matrixId) ?? original.label;
    mention = { ...original, label, person: { ...original.person, displayName: label } };
  }
  const mine = mention.kind === "person" && mention.matrixId === ctx.me;
  return <MentionChip key={k} mention={mention} className={mine ? "bg-accent text-surface" : undefined} />;
}

function intAttr(value: string): number | undefined {
  const n = Number(value);
  return Number.isFinite(n) ? n : undefined;
}

function isMath(el: Element): boolean {
  return el.namespaceURI === MATH_NAMESPACE;
}

function copyAttributes(el: Element, tag: string, k: string): Record<string, unknown> {
  const props: Record<string, unknown> = { key: k };
  const checkbox = tag === "input" && el.getAttribute("type") === "checkbox";
  for (const attr of [...el.attributes]) {
    const name = attr.name.toLowerCase();
    const value = attr.value;
    if (name === "class") props.className = value;
    else if (name.startsWith("aria-")) props[name] = value;
    else if (name === "data-callout") props["data-callout"] = value;
    else if (name === "href" && tag === "a") props.href = value;
    else if (name === "target" && tag === "a") props.target = value;
    else if (name === "rel" && tag === "a") props.rel = value;
    else if (name === "colspan") props.colSpan = intAttr(value);
    else if (name === "rowspan") {
      if (isMath(el)) props["rowspan"] = value;
      else props.rowSpan = intAttr(value);
    } else if (name === "columnspan") props["columnspan"] = value;
    else if (name === "columnalign") props["columnalign"] = value;
    else if (name === "align") props.align = value;
    else if (name === "start") props.start = intAttr(value);
    else if (name === "display") props.display = value;
    else if (name === "mathvariant") props.mathvariant = value;
    else if (name === "encoding") props.encoding = value;
    else if (name === "stretchy") props.stretchy = value;
    else if (name === "fence") props.fence = value;
    else if (name === "separator") props.separator = value;
    else if (name === "checked" && checkbox) props.checked = true;
    else if (name === "disabled" && checkbox) props.disabled = true;
    else if (name === "type" && checkbox && value.toLowerCase() === "checkbox") props.type = "checkbox";
    else if (name === "open" && tag === "details") props.open = value !== "false";
  }
  return props;
}

function elementChildren(el: Element, ctx: ConvertContext): React.ReactNode[] {
  return renderNodes([...el.childNodes], ctx);
}

function renderNodes(nodes: readonly ChildNode[], ctx: ConvertContext): React.ReactNode[] {
  const out: React.ReactNode[] = [];
  for (const node of nodes) {
    if (node.nodeType === Node.TEXT_NODE) {
      out.push(...renderText(node.textContent ?? "", ctx));
      continue;
    }
    if (node.nodeType !== Node.ELEMENT_NODE) continue;
    const el = node as Element;
    const tag = el.localName;
    const k = key(ctx);
    if (!ALLOWED_TAGS.has(tag)) {
      if (tag === "img") out.push(...renderText(el.getAttribute("alt") ?? "", ctx));
      else out.push(...renderText(el.textContent ?? "", ctx));
      continue;
    }
    const props = copyAttributes(el, tag, k);
    if (tag === "br" || tag === "hr") {
      out.push(React.createElement(tag, props));
      continue;
    }
    if (tag === "input") {
      if (el.getAttribute("type") !== "checkbox") continue;
      props.type = "checkbox";
      props.checked = el.hasAttribute("checked");
      props.disabled = true;
      props.readOnly = true;
      out.push(React.createElement("input", props));
      continue;
    }
    if (tag === "a") {
      out.push(...renderAnchor(el, props, ctx));
      continue;
    }
    const children = elementChildren(el, ctx);
    if (VOID_TAGS.has(tag)) {
      out.push(React.createElement(tag, props));
      continue;
    }
    out.push(React.createElement(tag, props, ...children));
  }
  return out;
}

function linkClasses(el: Element): string[] {
  return [...el.classList].map((c) => c.toLowerCase());
}

function isFootnoteLink(el: Element): boolean {
  const href = el.getAttribute("href") ?? "";
  const classes = linkClasses(el);
  return (
    classes.some((c) => c.includes("footnote") || c === "footnote-ref" || c === "footnote-backref") ||
    href.startsWith("#fn") ||
    href.startsWith("#footnote") ||
    href.startsWith("#user-content-fn") ||
    href.startsWith("#user-content-footnote")
  );
}

function renderAnchor(el: Element, props: Record<string, unknown>, ctx: ConvertContext): React.ReactNode[] {
  const href = el.getAttribute("href") ?? "";
  const classes = linkClasses(el);
  const k = typeof props.key === "string" ? props.key : key(ctx);
  if (classes.includes("wikilink") || classes.includes("tag") || isFootnoteLink(el)) return renderText(el.textContent ?? "", ctx);
  if (isMentionHref(href)) {
    const mentionProps: Record<string, unknown> = { ...props, href };
    delete mentionProps.target;
    delete mentionProps.rel;
    return [React.createElement("a", { ...mentionProps, key: k }, ...elementChildren(el, ctx))];
  }
  if (/^(https?:|mailto:|\/handbook\/)/iu.test(href)) {
    return [React.createElement("a", { ...props, key: k, href, target: "_blank", rel: "noopener noreferrer" }, ...elementChildren(el, ctx))];
  }
  return renderText(el.textContent ?? "", ctx);
}

export function MarkdownText({ text, me, names, className }: { text: string; me: string; names?: ReadonlyMap<string, string>; className?: string }) {
  const ready = useNotesReady();
  if (!ready || !hasMarkdownSyntax(text)) {
    return (
      <p className={cn(PLAIN_CLASS, className)}>
        <RichText text={text} me={me} names={names} />
      </p>
    );
  }

  const mentions: Mention[] = [];
  let source = "";
  for (const seg of mentionSegments(text)) {
    if (seg.kind === "chip") {
      const index = mentions.length;
      mentions.push(seg.mention);
      source += `${SENTINEL_OPEN}${index}${SENTINEL_CLOSE}`;
    } else {
      source += seg.text;
    }
  }

  const html = renderNote(neutralizeChatMarkdown(source), CHAT_RESOLVER, "md").html;
  const doc = new DOMParser().parseFromString(`<body>${html}</body>`, "text/html");
  const ctx: ConvertContext = { mentions, me, names, key: 0 };
  const rendered = renderNodes([...doc.body.childNodes], ctx);
  return <div className={cn(CHAT_CLASS, className)}>{rendered}</div>;
}
