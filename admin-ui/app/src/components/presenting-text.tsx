import * as React from "react";
import { presentingSpans } from "@/lib/private-text";

/* Text from other people (a message, a mail, a preview of either) while
 * presenting (lib/presenting.ts). `whole` hides all of it, for a preview in
 * a list, where a stranger's words are nobody's business; otherwise only
 * what lib/private-text.ts finds in it turns into bars. The bars are
 * `data-private`, so styles/presenting.css paints none of the text, and
 * they cannot be pressed open while the screen is seen. */
export function PresentingText({ text, whole }: { text: string; whole: boolean }) {
  const spans = React.useMemo(() => (whole ? [] : presentingSpans(text)), [text, whole]);
  if (whole) return <span data-private="">{text}</span>;
  if (spans.length === 0) return <>{text}</>;
  const parts: React.ReactNode[] = [];
  let last = 0;
  for (const span of spans) {
    if (span.start > last) parts.push(text.slice(last, span.start));
    parts.push(
      <span key={span.start} data-private="" data-testid="presenting-bar">
        {text.slice(span.start, span.end)}
      </span>,
    );
    last = span.end;
  }
  if (last < text.length) parts.push(text.slice(last));
  return <>{parts}</>;
}
