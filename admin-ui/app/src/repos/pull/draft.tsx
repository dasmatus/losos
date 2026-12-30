import * as React from "react";
import { Hint } from "@/components/hint";
import { Alert, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { GitPullRequestDraft } from "@keyline-icons/react";
import { git, type Pull, type Repo } from "../api";
import { failed } from "../parts";
import { isDraft } from "../talk-api";

/** In the merge box of a draft, instead of whether it can merge. */
export function DraftNotice() {
  const t = useT();
  return (
    <Alert data-draft>
      <KeylineIcon icon={GitPullRequestDraft} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertTitle>
        <Hint text={t("gitTalk.draft.about")}>
          <span>{t("gitTalk.draft.is")}</span>
        </Hint>
      </AlertTitle>
    </Alert>
  );
}

/** Marks a draft ready, or turns an open pull request back into one. */
export function DraftButton({ repo, pr, reload }: { repo: Repo; pr: Pull; reload: () => void }) {
  const t = useT();
  const [busy, setBusy] = React.useState(false);
  const draft = isDraft(pr);
  const turn = () => {
    setBusy(true);
    git
      .editPull(repo.owner.login, repo.name, pr.number, { draft: !draft })
      .then(reload, (err: unknown) => failed(t("git.merge.failed"), err))
      .finally(() => setBusy(false));
  };
  return (
    <Button size="sm" variant={draft ? "primary" : "ghost"} className={draft ? "order-last" : "text-ink"} disabled={busy} onClick={turn}>
      {t(draft ? "gitTalk.draft.ready" : "gitTalk.draft.back")}
    </Button>
  );
}
