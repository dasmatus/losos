import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { renderMdx } from "@/mdx/wasm";
import { RefsContext } from "./refs-context";
import type { Ctx } from "./markdown-ctx";
import { draw, parse } from "./markdown-html";
import type { Place } from "./markdown-place";
import { carryRaw } from "./markdown-raw";
import { ask } from "./questions";
import { useReadAside } from "./use-read";

/* A README, a pull request's description and a comment are Markdown. This
 * renders through the losos-mdx WASM crate ("md" flavour), then turns the
 * sanitized HTML into React through an explicit allowlist. No markup reaches
 * the page as markup.
 *
 * Raw HTML in the source goes through the crate's allowlist, with what it
 * has no place for carried past it (markdown-raw.ts), and CSS through
 * markdown-style.ts; scripts, forms and style sheets never get here. Unsafe
 * links are unwrapped. A link goes only to http(s), mailto or a path on the box.
 * Given the keys of the tracker's projects, `LOS-12` becomes a link to
 * that issue and `@eva` is set apart, as LosOS Repos reads them
 * (backend/forge-core/src/tracker/refs). On a pull request (RefsContext)
 * `#12` links to that issue or pull request of the repository. */

export function Markdown({
  source,
  className,
  issueKeys,
  pictures,
  place,
}: {
  source: string;
  className?: string;
  /** The tracker's project keys, to link `LOS-12` and mark `@eva`. */
  issueKeys?: ReadonlySet<string>;
  /** The issue it is written on, for pictures of other sites. */
  pictures?: string;
  /** The file it is, so that a picture or a link beside it is found. */
  place?: Place;
}) {
  const t = useT();
  // The page around it has this ready (questions.ts); plain text otherwise.
  const ready = useReadAside(ask.markdown()).data === true;
  const around = React.useContext(RefsContext);

  const html = React.useMemo(() => {
    if (!ready) return null;
    try {
      return renderMdx(carryRaw(source), "md").html;
    } catch {
      return null;
    }
  }, [source, ready]);

  const ctx = React.useMemo<Ctx>(
    () => ({
      issueKeys: issueKeys ?? around?.issueKeys ?? null,
      repo: around?.repo ?? null,
      pictures: pictures ?? around?.pictures ?? null,
      place: place ?? null,
      t: (key) => t(key as never),
    }),
    [issueKeys, pictures, place, around, t],
  );

  const content = React.useMemo(() => {
    if (html === null) return null;
    try {
      return draw(parse(html), ctx, true);
    } catch {
      return null;
    }
  }, [html, ctx]);

  // What the writer sized stays inside the text's own box.
  const styled = html?.includes("data-md-") === true;

  return (
    <div className={cn(styled && "overflow-x-auto overflow-y-hidden", "flex min-w-0 flex-col gap-3 text-[14px] leading-relaxed text-ink [overflow-wrap:anywhere]", className)} data-markdown>
      {content ?? <pre className="m-0 whitespace-pre-wrap font-sans text-[14px]">{source}</pre>}
    </div>
  );
}
