import * as React from "react";
import { useTheme } from "@/components/ui/theme-toggle";
import { MarkdownPicture } from "./markdown-picture";
import { tagOf } from "./markdown-tags";

/* A `<picture>`: the first of its sources that suits the screen, else the
 * `<img>` in it. Chosen here and not by the browser, since the person may
 * keep the box light on a dark computer, or the other way round. */

interface Source {
  media: string;
  src: string;
}

/** The sources written beside `img` in its `<picture>`; `placed` gives the
 *  address of each. */
export function sourcesOf(img: Element, placed: (src: string) => string): Source[] {
  if (img.parentElement?.getAttribute("data-md-tag") !== "picture") return [];
  return [...img.parentElement.children]
    .filter((el) => tagOf(el) === "source")
    .map((el) => ({
      media: el.getAttribute("data-md-media") ?? "",
      src: placed(/^\s*([^\s,]+)/u.exec(el.getAttribute("data-md-srcset") ?? "")?.[1] ?? ""),
    }))
    .filter(({ src }) => src !== "");
}

function suits(media: string, theme: string): boolean {
  const asked = media.replace(/\(\s*prefers-color-scheme\s*:\s*(dark|light)\s*\)/giu, (_, scheme: string) =>
    scheme.toLowerCase() === theme ? "(min-width: 0px)" : "(max-width: 0px)",
  );
  return asked.trim() === "" || window.matchMedia(asked).matches;
}

export function ChosenPicture({ src, sources, ...about }: { sources: readonly Source[] } & React.ComponentProps<typeof MarkdownPicture>) {
  const { resolvedTheme } = useTheme();
  const chosen = sources.find(({ media }) => suits(media, resolvedTheme))?.src ?? src;
  return <MarkdownPicture key={chosen} src={chosen} {...about} />;
}
