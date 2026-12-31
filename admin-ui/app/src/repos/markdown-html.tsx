/* Git Markdown HTML (from losos-mdx renderMdx, "md" flavour) to React.
 *
 * The HTML comes from the crate's allowlist; it is read with DOMParser,
 * which runs nothing, and turned into React elements through an explicit
 * element/attribute allowlist. No markup reaches the page as markup.
 *
 * What a writer asks of an element's look goes through markdown-style.ts.
 *
 * Interceptions preserve Git behaviour: suggestion fences, issue refs,
 * @mentions, in-app links, table alignment as classes (CSP), and
 * javascript: links unwrapped. */

import * as React from "react";
import { Link } from "react-router-dom";
import { gp } from "./paths";
import { isRecording } from "./tracker/files";
import type { Ctx } from "./markdown-ctx";
import { inApp, isWikisRoute, mentionFromHref, safeHref } from "./markdown-links";
import { MarkdownPicture, type PictureProps } from "./markdown-picture";
import { placedLink, placedPicture } from "./markdown-place";
import { refs } from "./markdown-refs";
import { ChosenPicture, sourcesOf } from "./markdown-sources";
import { styleOf } from "./markdown-style";
import { classOf, drawnTags, tagOf } from "./markdown-tags";
import { MentionChip } from "@/components/mention-chip";
import { isMentionHref } from "@/lib/mentions";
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

const VOID = new Set(["br", "hr", "img", "input", "wbr"]);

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
      <figcaption className="border-b border-line bg-sunk px-3 py-1.5 text-[12px] font-medium text-ink">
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
      const names = node.parentElement?.closest("a, code") == null;
      out.push(...(names ? refs(text, `t${key}`, ctx) : [text]));
      return;
    }
    if (node.nodeType !== Node.ELEMENT_NODE) return;
    const el = node as Element;
    const tag = tagOf(el);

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

    // One that chooses for the picture beside it.
    if (tag === "source") return;

    const children = (): React.ReactNode[] => draw([...el.childNodes], ctx, false);
    if (!drawnTags.has(tag)) {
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
      } else if ((attr.name.startsWith("data-") && !attr.name.startsWith("data-md-")) || attr.name.startsWith("aria-")) {
        props[attr.name] = attr.value;
      }
    }

    props.className = cn(classOf(el), props.className as string | undefined) || undefined;
    const style = styleOf(el);
    if (style !== undefined) props.style = style;

    if (tag === "a") {
      const written = typeof props.href === "string" ? props.href : "";
      const href = placedLink(ctx.place, written);
      const safe = safeHref(href);
      if (safe === null) {
        // Unwrap unsafe links (javascript: mapped by crate) - keep children.
        out.push(<React.Fragment key={key}>{children()}</React.Fragment>);
        return;
      }
      props.href = safe;
      if (isRecording(safe)) {
        out.push(<audio key={key} src={safe} controls preload="metadata" className="max-w-full" aria-label={el.textContent ?? ""} />);
        return;
      }
      if (href === written && isMentionHref(safe)) {
        const label = (el.textContent ?? "").replace(/^@/, "").trim() || safe;
        out.push(<MentionChip key={key} mention={mentionFromHref(safe, label)} href={safe} />);
        return;
      }
      props.className = cn("text-accent underline underline-offset-2", props.className as string | undefined);
      if (/^https?:/iu.test(safe) || /^mailto:/iu.test(safe)) {
        props.rel = "noreferrer noopener";
        props.target = "_blank";
      } else if (href !== written || inApp(safe)) {
        const { key: _k, href: _to, rel: _r, target: _t, ...rest } = props;
        out.push(
          <Link key={key} to={safe.startsWith("/") ? (isWikisRoute(safe) ? safe : gp(safe)) : safe} {...rest}>
            {children()}
          </Link>,
        );
        return;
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

    if (tag === "blockquote") props.className = cn("border-l-2 border-line pl-3 text-ink", props.className as string | undefined);
    if (tag === "hr") props.className = cn("border-line", props.className as string | undefined);
    if (tag === "code" && el.parentElement?.localName !== "pre") {
      props.className = cn("rounded-sm bg-sunk px-1 py-0.5 font-mono text-[0.9em]", props.className as string | undefined);
    }
    if (/^h[1-6]$/u.test(tag)) {
      const shifted = Math.min(Number(tag[1]) + 1, 6);
      const cls = ["text-[19px]", "text-[17px]", "text-[15px]", "text-[14px]", "text-[13.5px]", "text-[13px]"][shifted - 2] ?? "text-[13px]";
      props.className = cn("font-semibold tracking-tight", cls, props.className as string | undefined);
      out.push(React.createElement(`h${shifted}`, props, ...children()));
      return;
    }
    if (tag === "ul") props.className = cn("flex flex-col gap-1 pl-5 list-disc", props.className as string | undefined);
    if (tag === "ol") props.className = cn("flex flex-col gap-1 pl-5 list-decimal", props.className as string | undefined);

    if (tag === "input" && el.getAttribute("type") === "checkbox") {
      props.className = cn("task-box mr-1.5 align-middle", props.className as string | undefined);
      props.disabled = true;
      out.push(React.createElement("input", props));
      return;
    }

    if (tag === "img") {
      const { src = "", alt = "", title, className } = props as Partial<PictureProps>;
      const about = { alt, title, className, style, page: ctx.pictures, linked: el.closest("a") !== null };
      const sources = sourcesOf(el, (address) => placedPicture(ctx.place, address));
      const own = placedPicture(ctx.place, src);
      out.push(sources.length === 0 ? <MarkdownPicture key={key} src={own} {...about} /> : <ChosenPicture key={key} src={own} sources={sources} {...about} />);
      return;
    }

    out.push(VOID.has(tag) ? React.createElement(tag, props) : React.createElement(tag, props, ...children()));
  });
  return out;
}
