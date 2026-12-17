/* A LosOS Office comment as it lands in the document's room
 * (backend/src/office_rooms/comment.rs): who said what about which words,
 * and a link back to them in the document. */

import { useT } from "@/lib/i18n-react";

/** Only a same-box document link is followed, whatever the event claims. */
function officeHref(raw: unknown): string | null {
  if (typeof raw !== "string") return null;
  try {
    const url = new globalThis.URL(raw, "http://losos.local");
    if (url.protocol !== "http:" && url.protocol !== "https:") return null;
    if (!url.pathname.startsWith("/cloud/office/")) return null;
    return `${url.pathname}${url.search}${url.hash}`;
  } catch {
    return null;
  }
}

export function OfficeComment({ content }: { content: Record<string, unknown> }) {
  const t = useT();
  const word = (key: string) => (typeof content[key] === "string" ? (content[key] as string) : "");
  const href = officeHref(content["permalink"]);
  return (
    <div className="rounded-md border border-border bg-muted/30 px-2.5 py-2" data-office-comment>
      <p className="mb-1 text-[12.5px] text-muted">{t("chat.office.comment.in", { name: word("name") })}</p>
      <blockquote className="border-l-2 border-accent pl-2 text-[14.5px] leading-relaxed break-words">“{word("quote")}”</blockquote>
      {word("text") !== "" && <p className="mt-1.5 text-[14.5px] leading-relaxed break-words" data-office-comment-text>{word("text")}</p>}
      {href !== null && (
        <a href={href} className="mt-1.5 inline-block text-[13px] text-accent underline">
          {t("chat.office.comment.open")}
        </a>
      )}
    </div>
  );
}
