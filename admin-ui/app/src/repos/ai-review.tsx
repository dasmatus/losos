import * as React from "react";
import { toast } from "@/components/ui/toast";
import { PaneSection } from "@/screens/settings/rows";
import { useT } from "@/lib/i18n-react";
import { git } from "./api";
import { failed, SwitchField } from "./parts";
import { ask } from "./questions";
import { tell, useReadCard } from "./use-read";

/* The repository's AI review switch: whether LosOS Reviewer, the box's
 * own code model, reviews this repository's pull requests. Off until an
 * administrator turns it on; it cannot be turned on while the box has no
 * code model (Build with AI off). */

export function AiReviewSetting({ owner, repo }: { owner: string; repo: string }) {
  const t = useT();
  const s = useReadCard(ask.aiReviewer(owner, repo));
  const [busy, setBusy] = React.useState(false);
  if (s === null) return null;
  const description = !s.available
    ? t("gitReview.unavailable")
    : s.model !== undefined && s.model !== null
      ? t("gitReview.hintModel", { model: s.model })
      : t("gitReview.hint");

  return (
    <PaneSection title={t("gitReview.title")}>
      <div className="flex max-w-xl flex-col gap-3 rounded-card border border-line bg-surface p-4" data-ai-review-setting={s.enabled ? "on" : "off"}>
        <SwitchField
          label={t("gitReview.label")}
          description={description}
          checked={s.enabled}
          disabled={busy || s.canChange === false || (!s.enabled && !s.available)}
          onChange={(on) => {
            if (busy) return;
            setBusy(true);
            git.setAiReview(owner, repo, on).then(
              (next) => {
                setBusy(false);
                tell(ask.aiReviewer(owner, repo), next);
                toast.success(t(on ? "gitReview.turnedOn" : "gitReview.turnedOff"));
              },
              (err: unknown) => {
                setBusy(false);
                failed(t("gitReview.failed"), err);
              },
            );
          }}
        />
      </div>
    </PaneSection>
  );
}
