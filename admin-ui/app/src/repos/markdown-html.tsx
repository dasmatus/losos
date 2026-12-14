import * as React from "react";
import { Link } from "react-router-dom";
import { gp } from "./paths";
import { MentionChip } from "@/components/mention-chip";
import { isMentionHref, type Mention } from "@/lib/mentions";
import { cn } from "@/lib/utils";
import { useHighlightedCode } from "@/hooks/use-highlighted-code";
import {
  CodeBlock,
  CodeBlockActions,
  CodeBlockContent,
  CodeBlockCopyButton,
  CodeBlockHeader,
  CodeBlockTitle,
} from "@/components/ui/code-block";

/* Git Markdown HTML (from losos-mdx renderMdx, "md" flavour) to React.
 *
 * The HTML comes from the crate's allowlist; it is read with DOMParser,
 * which runs nothing, and turned into React elements through an explicit
 * element/attribute allowlist. No markup reaches the page as markup.
 *
 * Interceptions preserve Git behaviour: suggestion fences, issue refs,
 * @mentions, in-app links, table alignment as classes (CSP), and
 * javascript: links unwrapped. */

export interface Ctx {
  issueKeys: ReadonlySet<string> | null;
  t: (key: string) => string;
}

const TAGS = new Set([
  "a",
  "abbr",
  "aside",
  "blockquote",
  "br",
  "caption",
  "code",
  "del",
  "details",
  "div",
  "em",
  "figcaption",
  "figure",
  "footer",
  "h1",
  "h2",
  "h3",
  "h4",
  "h5",
  "h6",
  "header",
  "hr",
  "img",
  "input",
  "kbd",
  "li",
  "mark",
  "math",
  "mrow",
  "mi",
  "mn",
  "mo",
  "ms",
  "mtext",
  "mspace",
  "msup",
  "msub",
  "msubsup",
  "mfrac",
  "msqrt",
  "mroot",
  "mtable",
  "mtr",
  "mtd",
  "munderover",
  "munder",
  "mover",
  "mpadded",
  "mphantom",
  "mstyle",
  "merror",
  "semantics",
  "annotation",
  "nav",
  "ol",
  "p",
  "pre",
  "s",
  "section",
  "small",
  "span",
  "strong",
  "sub",
  "summary",
  "sup",
  "table",
  "tbody",
  "td",
  "th",
  "thead",
  "time",
  "tr",
  "u",
  "ul",
]);

const VOID = new Set(["br", "hr", "img", "input"]);

const ATTRIBUTES: Record<string, string> = {
  class: "className",
  id: "id",
  href: "href",
  title: "title",
  src: "src",
  alt: "alt",
  start: "start",
  colspan: "colSpan",
  rowspan: "rowSpan",
  datetime: "dateTime",
  rel: "rel",
  checked: "checked",
  disabled: "disabled",
  type: "type",
  open: "open",
  loading: "loading",
  // MathML
  display: "display",
  mathvariant: "mathvariant",
  xmlns: "xmlns",
  encoding: "encoding",
};

const OTHER_DOCUMENTS = ["/api/", "/auth/", "/basic/", "/chat/", "/cloud/", "/repos/", "/handbook/", "/kb/", "/manage/", "/wiki/"];

function mentionFromHref(href: string, label: string): Mention {
  if (href.startsWith("/repos/issues/")) {
    const key = href.slice("/repos/issues/".length).split(/[/?#]/)[0] ?? label;
    return { kind: "issue", id: `md:${href}`, label, detail: key, href, key };
  }
  if (href.startsWith("/mail")) return { kind: "mail", id: `md:${href}`, label, detail: "", href };
  if (href.startsWith("/chat")) return { kind: "chat", id: `md:${href}`, label, detail: "", href };
  if (href.startsWith("/repos/")) return { kind: "git", id: `md:${href}`, label, detail: "", href };
  return { kind: "file", id: `md:${href}`, label, detail: "", href, dir: false };
}

function inApp(href: string): boolean {
  return href.startsWith("/") && !href.startsWith("//") && !OTHER_DOCUMENTS.some((p) => href === p.slice(0, -1) || href.startsWith(p));
}

// /wikis is an admin-UI root route, not a Git page: keep it unprefixed.
function isWikisRoute(path: string): boolean {
  return path === "/wikis" || path.startsWith("/wikis/");
}

function safeHref(url: string): string | null {
  // The MDX crate maps javascript: targets to "#"; unwrap those instead of
  // keeping a dead link. Legitimate in-page anchors keep a fragment name.
  if (url === "#") return null;
  if (/^(https?:|mailto:)/iu.test(url)) return url;
  if (url.startsWith("/") && !url.startsWith("//")) return url;
  if (url.startsWith("#") && url.length > 1) return url;
  return null;
}

const REFS =
  /\b([A-Z][A-Z0-9]{1,5})-(\d+)\b|(^|[^\w.@])@([A-Za-z0-9][A-Za-z0-9_.-]*[A-Za-z0-9]|[A-Za-z0-9])/gu;

export function refs(text: string, key: string, ctx: Ctx): React.ReactNode[] {
  if (ctx.issueKeys === null) return [text];
  const keys = ctx.issueKeys;
  const out: React.ReactNode[] = [];
  let last = 0;
  let n = 0;
  for (const m of text.matchAll(REFS)) {
    const k = `${key}-r${n++}`;
    if (m[1] !== undefined && m[2] !== undefined) {
      if (!keys.has(m[1])) continue;
      if (m.index > last) out.push(text.slice(last, m.index));
      out.push(
        <Link key={k} to={gp(`/issues/${m[1]}-${m[2]}`)} className="font-medium text-accent hover:underline" data-issue-ref>
          {m[0]}
        </Link>,
      );
      last = m.index + m[0].length;
    } else if (m[4] !== undefined) {
      const at = m.index + (m[3]?.length ?? 0);
      if (at > last) out.push(text.slice(last, at));
      out.push(
        <MentionChip
          key={k}
          mention={{
            kind: "person",
            id: `person:${m[4]}`,
            label: m[4]!,
            detail: `@${m[4]}`,
            person: {
              name: m[4]!,
              displayName: m[4]!,
              pronouns: "",
              about: "",
              accent: "teal",
              accentChosen: false,
              picture: null,
              banner: null,
            },
          }}
          interactive={false}
        />,
      );
      last = at + 1 + m[4].length;
    }
  }
  if (last < text.length) out.push(text.slice(last));
  return out;
}

export function parse(html: string): ChildNode[] {
  const doc = new DOMParser().parseFromString(`<body>${html}</body>`, "text/html");
  return [...doc.body.childNodes];
}

function alignClass(value: string | null): string | undefined {
  if (value === "center") return "text-center";
  if (value === "right") return "text-right";
  if (value === "left") return "text-left";
  return undefined;
}

function langFromCode(el: Element): string {
  for (const cls of [...el.classList]) {
    if (cls.startsWith("language-")) return cls.slice("language-".length);
  }
  return "";
}

function isSuggestion(pre: Element): boolean {
  const code = pre.firstElementChild;
  return code?.localName === "code" && code.classList.contains("language-suggestion");
}

function SuggestionFigure({ text, caption }: { text: string; caption: string }) {
  return (
    <figure className="overflow-hidden rounded-control border border-line" data-suggestion>
      <figcaption className="border-b border-line bg-sunk px-3 py-1.5 text-[12px] font-medium text-muted">
        {caption}
      </figcaption>
      <pre className="overflow-x-auto bg-ok/10 px-3 py-2 font-mono text-[12.5px] leading-snug">
        <code>{text}</code>
      </pre>
    </figure>
  );
}

function MarkdownCodeBlock({ text, lang }: { text: string; lang: string }) {
  const highlighted = useHighlightedCode(text, lang);
  const label = lang === "" ? "text" : lang;
  return (
    <CodeBlock size="sm" className="overflow-hidden" data-code-block>
      <CodeBlockHeader>
        <CodeBlockTitle>{label}</CodeBlockTitle>
        <CodeBlockActions>
          <CodeBlockCopyButton value={text} size="icon-xs" className="[&_svg]:size-3.5" />
        </CodeBlockActions>
      </CodeBlockHeader>
      <CodeBlockContent className="font-mono text-[12.5px] leading-snug">
        {highlighted}
      </CodeBlockContent>
    </CodeBlock>
  );
}

export function draw(nodes: readonly ChildNode[], ctx: Ctx, top = false): React.ReactNode[] {
  const out: React.ReactNode[] = [];
  nodes.forEach((node, key) => {
    if (node.nodeType === Node.TEXT_NODE) {
      const text = node.textContent ?? "";
      if (top && text.trim() === "") return;
      out.push(...refs(text, `t${key}`, ctx));
      return;
    }
    if (node.nodeType !== Node.ELEMENT_NODE) return;
    const el = node as Element;
    const tag = el.localName;

    if (tag === "pre") {
      const code = el.firstElementChild?.localName === "code" ? el.firstElementChild : el.querySelector("code");
      const text = code?.textContent ?? el.textContent ?? "";
      if (isSuggestion(el)) {
        out.push(<SuggestionFigure key={key} text={text} caption={ctx.t("git.markdown.suggestion")} />);
        return;
      }
      out.push(<MarkdownCodeBlock key={key} text={text} lang={code ? langFromCode(code) : ""} />);
      return;
    }

    const children = (): React.ReactNode[] => draw([...el.childNodes], ctx, false);
    if (!TAGS.has(tag)) {
      out.push(<React.Fragment key={key}>{children()}</React.Fragment>);
      return;
    }

    const props: Record<string, unknown> = { key };
    for (const attr of [...el.attributes]) {
      if (attr.name === "align") {
        const cls = alignClass(attr.value);
        if (cls) props.className = cn(props.className as string | undefined, cls);
        continue;
      }
      const name = ATTRIBUTES[attr.name];
      if (name !== undefined) {
        if (name === "checked" || name === "disabled" || name === "open") props[name] = true;
        else props[name] = attr.value;
      } else if (attr.name.startsWith("data-") || attr.name.startsWith("aria-")) {
        props[attr.name] = attr.value;
      }
    }

    if (tag === "a") {
      const href = typeof props.href === "string" ? props.href : "";
      const safe = safeHref(href);
      if (safe === null) {
        // Unwrap unsafe links (javascript: mapped by crate) - keep children.
        out.push(<React.Fragment key={key}>{children()}</React.Fragment>);
        return;
      }
      props.href = safe;
      if (isMentionHref(safe)) {
        const label = (el.textContent ?? "").replace(/^@/, "").trim() || safe;
        out.push(<MentionChip key={key} mention={mentionFromHref(safe, label)} href={safe} />);
        return;
      }
      if (/^https?:/iu.test(safe) || /^mailto:/iu.test(safe)) {
        props.className = cn("text-accent underline underline-offset-2", props.className as string | undefined);
        props.rel = "noreferrer noopener";
        props.target = "_blank";
      } else {
        props.className = cn("text-accent underline underline-offset-2", props.className as string | undefined);
        if (inApp(safe)) {
          const { key: _k, href: _to, rel: _r, target: _t, ...rest } = props;
          out.push(
            <Link key={key} to={safe.startsWith("/") ? (isWikisRoute(safe) ? safe : gp(safe)) : safe} {...rest}>
              {children()}
            </Link>,
          );
          return;
        }
      }
    }

    if (tag === "table") {
      props.className = cn("w-full border-collapse text-[13px] [overflow-wrap:normal]", props.className as string | undefined);
      out.push(
        <div key={key} className="overflow-x-auto rounded-control border border-line">
          {React.createElement("table", props, ...children())}
        </div>,
      );
      return;
    }
    if (tag === "thead") props.className = cn("bg-sunk", props.className as string | undefined);
    if (tag === "th")
      props.className = cn("border-b border-line px-3 py-1.5 text-left font-semibold", props.className as string | undefined);
    if (tag === "td") props.className = cn("px-3 py-1.5 align-top", props.className as string | undefined);
    if (tag === "tr") props.className = cn("border-t border-line first:border-t-0", props.className as string | undefined);

    if (tag === "blockquote") props.className = cn("border-l-2 border-line pl-3 text-muted", props.className as string | undefined);
    if (tag === "hr") props.className = cn("border-line", props.className as string | undefined);
    if (tag === "code" && el.parentElement?.localName !== "pre") {
      props.className = cn("rounded-sm bg-sunk px-1 py-0.5 font-mono text-[0.9em]", props.className as string | undefined);
    }
    if (/^h[1-6]$/u.test(tag)) {
      const level = Number(tag[1]);
      const shifted = Math.min(level + 1, 6);
      const cls = ["text-[19px]", "text-[17px]", "text-[15px]", "text-[14px]", "text-[13.5px]", "text-[13px]"][shifted - 2] ?? "text-[13px]";
      props.className = cn("font-semibold tracking-tight", cls, props.className as string | undefined);
      out.push(React.createElement(`h${shifted}`, props, ...children()));
      return;
    }
    if (tag === "ul") props.className = cn("flex flex-col gap-1 pl-5 list-disc", props.className as string | undefined);
    if (tag === "ol") props.className = cn("flex flex-col gap-1 pl-5 list-decimal", props.className as string | undefined);
    if (tag === "p") props.className = cn(props.className as string | undefined);

    if (tag === "input" && el.getAttribute("type") === "checkbox") {
      props.className = cn("task-box mr-1.5 align-middle", props.className as string | undefined);
      props.disabled = true;
      out.push(React.createElement("input", props));
      return;
    }

    if (tag === "img") {
      props.loading = "lazy";
      props.className = cn("inline-block max-w-full rounded-control align-middle", props.className as string | undefined);
    }

    out.push(VOID.has(tag) ? React.createElement(tag, props) : React.createElement(tag, props, ...children()));
  });
  return out;
}
