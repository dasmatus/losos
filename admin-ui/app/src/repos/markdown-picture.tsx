import * as React from "react";
import { cn } from "@/lib/utils";

/* A picture in Markdown. One of another site is asked of the box, which
 * reads it (backend/src/forge/pictures/linked.rs), so that site never learns
 * who is on the page. */

export interface PictureProps {
  src: string;
  alt: string;
  title?: string | undefined;
  className?: string | undefined;
  style?: React.CSSProperties | undefined;
}

/** Whether an address leads to another site. */
function elsewhere(src: string): boolean {
  return /^https?:\/\//iu.test(src) && !src.startsWith(`${window.location.origin}/`);
}

/** Where the box serves a picture that `page` shows: `page` is the pull
 *  request or the issue below LosOS Repos' API. */
export function boxAddress(page: string, src: string): string {
  return `/repos/api/v1/${page}/picture?url=${encodeURIComponent(src)}`;
}

/** The picture; one that cannot be shown is a link with its description.
 *  `linked` is whether it stands in a link already. */
export function MarkdownPicture({ src, page, linked, alt, title, className, style }: PictureProps & { page: string | null; linked: boolean }) {
  const [failed, setFailed] = React.useState(false);
  const other = elsewhere(src);
  if (failed || (other && page === null)) {
    const words = alt.trim() === "" ? src : alt;
    return linked || !other ? (
      <span>{words}</span>
    ) : (
      <a href={src} target="_blank" rel="noreferrer noopener" className="text-accent underline underline-offset-2">
        {words}
      </a>
    );
  }
  const shown = other && page !== null ? boxAddress(page, src) : src;
  const picture = (
    <img
      src={shown}
      alt={alt}
      title={title}
      loading="lazy"
      className={cn("inline-block max-w-full rounded-control align-middle", className)}
      style={style}
      onError={() => setFailed(true)}
      data-elsewhere={other ? "" : undefined}
    />
  );
  return linked || !other ? (
    picture
  ) : (
    <a href={shown} target="_blank" rel="noreferrer noopener">
      {picture}
    </a>
  );
}
