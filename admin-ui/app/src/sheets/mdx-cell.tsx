/* A cell of MDX as the sanitizer in WebAssembly draws it. What is drawn once
 * is kept, so a cell that scrolls back in is there at once. */

import * as React from "react";
import { loadMdx, renderMdx, type Resolver } from "@/mdx/wasm";

enum Kept {
  Cells = 2_000,
}

/* A cell has no vault to resolve a [[note]] or an attachment against, so
 * those resolve to nothing; ordinary links keep their path the way Notes
 * and Slides resolve one. The crate's allowlist still strips hostile URLs. */
const resolver: Resolver = {
  note: () => null,
  file: () => null,
  href: (path, sub) => {
    const safe = /^(https?:\/\/|\/|#|\.\/)/i.test(path) ? path : "#";
    return sub === "" ? safe : `${safe}#${encodeURIComponent(sub)}`;
  },
};

/** The renderer once it is here, and what it has drawn so far. */
class Drawn {
  static #ready = false;
  static readonly #html = new Map<string, string>();

  static async load(): Promise<void> {
    await loadMdx();
    Drawn.#ready = true;
  }

  /** The HTML of a source, or null while the renderer is on its way. */
  static of(source: string): string | null {
    const known = Drawn.#html.get(source);
    if (known !== undefined || !Drawn.#ready) return known ?? null;
    const { html } = renderMdx(source, "mdx", resolver);
    if (Drawn.#html.size >= Kept.Cells) Drawn.#html.clear();
    Drawn.#html.set(source, html);
    return html;
  }
}

export const MdxCell = React.memo(function MdxCell({ source, onDrawn }: { source: string; onDrawn: () => void }) {
  const [html, setHtml] = React.useState(() => Drawn.of(source));
  const [shown, setShown] = React.useState(source);
  if (shown !== source) {
    setShown(source);
    setHtml(Drawn.of(source));
  }
  React.useEffect(() => {
    if (html !== null) return;
    let live = true;
    void Drawn.load().then(() => {
      if (live) setHtml(Drawn.of(source));
    }).catch(() => undefined);
    return () => {
      live = false;
    };
  }, [html, source]);
  // The row grows to fit it, and only the grid knows the rows.
  React.useLayoutEffect(onDrawn, [html, onDrawn]);
  // `html` is the allowlist output of losos-mdx's sanitizer, compiled to
  // wasm from the same crate the service renders with. No script, event
  // handler or style attribute can survive it.
  return <div data-testid="sheets-mdx" className="mdx-document text-[13px]" dangerouslySetInnerHTML={{ __html: html ?? "" }} />;
});
