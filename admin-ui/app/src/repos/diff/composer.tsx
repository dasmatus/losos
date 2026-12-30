import * as React from "react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Textarea } from "@/components/ui/textarea";
import { useT } from "@/lib/i18n-react";
import type { NewLine } from "../api";
import { Markdown } from "../markdown";

/* A comment on a line that is not sent yet: being written, or waiting in the
 * review it goes with. */

export function PendingComment({ comment, onDrop }: { comment: NewLine; onDrop: () => void }) {
  const t = useT();
  return (
    <div className="flex flex-col gap-2 rounded-control border border-dashed border-accent bg-surface px-3 py-3" data-pending>
      <div className="flex items-center gap-2">
        <Badge variant="local">{t("git.review.pending")}</Badge>
        <Button variant="ghost" size="xs" className="ml-auto" onClick={onDrop}>
          {t("git.review.drop")}
        </Button>
      </div>
      <Markdown source={comment.body} className="text-[13.5px]" />
    </div>
  );
}

export function LineComposer({
  onCancel,
  onAdd,
  onNow,
}: {
  onCancel: () => void;
  onAdd: (body: string) => void;
  onNow: (body: string) => Promise<void>;
}) {
  const t = useT();
  const [text, setText] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const body = text.trim();
  return (
    <div className="flex flex-col gap-2 rounded-control border border-line bg-surface px-3 py-3" data-composer>
      <Textarea rows={3} value={text} onChange={(e) => setText(e.target.value)} aria-label={t("git.review.lineComment")} placeholder={t("git.review.linePlaceholder")} autoFocus />
      <div className="flex flex-wrap justify-end gap-2">
        <Button size="sm" variant="ghost" onClick={onCancel}>
          {t("git.cancel")}
        </Button>
        <Button
          size="sm"
          variant="secondary"
          disabled={body === "" || busy}
          onClick={() => {
            setBusy(true);
            onNow(body).catch(() => setBusy(false));
          }}
        >
          {t("git.review.commentNow")}
        </Button>
        <Button size="sm" disabled={body === "" || busy} onClick={() => onAdd(body)}>
          {t("git.review.addToReview")}
        </Button>
      </div>
    </div>
  );
}
