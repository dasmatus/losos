import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { loadMdx, renderMdx } from "@/mdx/wasm";
import { draw, parse, type Ctx } from "./markdown-html";

/* A README, a pull request's description and a comment are Markdown. This
 * renders through the losos-mdx WASM crate ("md" flavour), then turns the
 * sanitized HTML into React through an explicit allowlist. No markup reaches
 * the page as markup.
 *
 * Raw HTML in the source is handled by the crate's allowlist; unsafe links
 * are unwrapped. A link goes only to http(s), mailto or a path on the box.
 * Given the keys of the tracker's projects, `LOS-12` becomes a link to
 * that issue and `@eva` is set apart, as LosOS Repos reads them
 * (backend/forge-core/src/tracker/refs). */

export function Markdown({
  source,
  className,
  issueKeys,
}: {
  source: string;
  className?: string;
  /** The tracker's project keys, to link `LOS-12` and mark `@eva`. */
  issueKeys?: ReadonlySet<string>;
}) {
  const t = useT();
  const [ready, setReady] = React.useState(false);

  React.useEffect(() => {
    let ok = true;
    void loadMdx()
      .then(() => {
        if (ok) setReady(true);
      })
      .catch(() => {
        /* keep plain-text fallback */
      });
    return () => {
      ok = false;
    };
  }, []);

  const html = React.useMemo(() => {
    if (!ready) return null;
    try {
      return renderMdx(source, "md").html;
    } catch {
      return null;
    }
  }, [source, ready]);

  const ctx = React.useMemo<Ctx>(() => ({ issueKeys: issueKeys ?? null, t: (key) => t(key as never) }), [issueKeys, t]);

  const content = React.useMemo(() => {
    if (html === null) return null;
    try {
      return draw(parse(html), ctx, true);
    } catch {
      return null;
    }
  }, [html, ctx]);

  return (
    <div className={cn("flex min-w-0 flex-col gap-3 text-[14px] leading-relaxed text-ink [overflow-wrap:anywhere]", className)} data-markdown>
      {content ?? <pre className="m-0 whitespace-pre-wrap font-sans text-[14px]">{source}</pre>}
    </div>
  );
}
