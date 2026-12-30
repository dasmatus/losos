import * as React from "react";
import { Hint } from "@/components/hint";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Alert as AlertIcon, CircleCheck, GitMerge } from "@keyline-icons/react";
import { git, GitError, type MergeStyle, type Pull, type Repo } from "../api";
import { failed, SwitchField } from "../parts";
import { useMe } from "../store";
import { isDraft } from "../talk-api";
import { AutoMergeRow } from "./auto-merge";
import { DraftButton, DraftNotice } from "./draft";

type Props = { repo: Repo; pr: Pull; reload: () => void };

/* Merge, close or reopen. What the state means is the tooltip of its title,
 * and what each merge style does is the tooltip of the style picker. */
export function MergeBox({ repo, pr, reload }: Props) {
  const t = useT();
  const me = useMe();
  const [busy, setBusy] = React.useState(false);
  const author = me !== null && me.login === pr.user.login;
  const writer = pr.permission === "write" || pr.permission === "admin";
  const setState = (state: "open" | "closed") => {
    setBusy(true);
    git.editPull(repo.owner.login, repo.name, pr.number, { state }).then(
      () => {
        setBusy(false);
        reload();
      },
      (err: unknown) => {
        setBusy(false);
        failed(t("git.merge.failed"), err);
      },
    );
  };
  if (pr.merged) {
    return (
      <Alert variant="ok" data-merge-box="merged">
        <KeylineIcon icon={GitMerge} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        <AlertTitle>
          <Hint text={t("git.merge.doneBody", { base: pr.base.ref })}>
            <span>{t("git.merge.done")}</span>
          </Hint>
        </AlertTitle>
      </Alert>
    );
  }
  if (pr.state === "closed") {
    return (
      <Alert data-merge-box="closed">
        <AlertTitle>{t("git.merge.closed")}</AlertTitle>
        {(writer || author) && (
          <AlertDescription>
            <Button size="sm" variant="secondary" className="mt-2" disabled={busy} onClick={() => setState("open")}>
              {t("git.merge.reopen")}
            </Button>
          </AlertDescription>
        )}
      </Alert>
    );
  }
  return (
    <section className="flex flex-col gap-3 rounded-card border border-line bg-surface p-4" data-merge-box="open">
      {isDraft(pr) ? <DraftNotice /> : <MergeVerdict pr={pr} author={author} />}
      {pr.can_merge && pr.mergeable && <MergeControls repo={repo} pr={pr} reload={reload} busy={busy} setBusy={setBusy} />}
      <AutoMergeRow repo={repo} pr={pr} reload={reload} />
      {(writer || author) && (
        <div className="flex flex-wrap justify-end gap-2">
          <DraftButton repo={repo} pr={pr} reload={reload} />
          <Button size="sm" variant="ghost" className="text-ink" disabled={busy} onClick={() => setState("closed")}>
            {t("git.merge.close")}
          </Button>
        </div>
      )}
    </section>
  );
}

function MergeVerdict({ pr, author }: { pr: Pull; author: boolean }) {
  const t = useT();
  const changes = pr.reviewers.filter((r) => r.state === "changes_requested");
  const approvals = pr.reviewers.filter((r) => r.state === "approved");
  const conflicted = pr.conflicts.length > 0 || !pr.mergeable;
  const why = conflicted
    ? t("git.merge.conflictsBody", { base: pr.base.ref, head: pr.head.ref })
    : changes.length > 0
      ? t("git.merge.changesBy", { names: changes.map((r) => r.login).join(", ") })
      : approvals.length > 0
        ? t("git.merge.approvedBy", { names: approvals.map((r) => r.login).join(", ") })
        : t("git.merge.noReview");
  const about = [
    why,
    pr.behind_by > 0 ? t("git.merge.behind", { count: pr.behind_by, base: pr.base.ref }) : null,
    !pr.can_merge && !author ? t("git.merge.notYours") : null,
  ]
    .filter((x) => x !== null)
    .join(" ");
  const variant = conflicted ? "crit" : changes.length > 0 ? "warn" : "ok";
  const title: MessageKey = conflicted ? "git.merge.conflicts" : changes.length > 0 ? "git.merge.changesRequested" : "git.merge.clean";
  return (
    <Alert variant={variant}>
      <KeylineIcon icon={variant === "ok" ? CircleCheck : AlertIcon} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertTitle>
        <Hint text={about}>
          <span>{t(title)}</span>
        </Hint>
      </AlertTitle>
      {pr.conflicts.length > 0 && (
        <ul className="col-start-2 mt-1.5 list-disc pl-5 font-mono text-[12px] text-ink">
          {pr.conflicts.map((f) => (
            <li key={f}>{f}</li>
          ))}
        </ul>
      )}
    </Alert>
  );
}

type ControlProps = Props & { busy: boolean; setBusy: (busy: boolean) => void };

function MergeControls({ repo, pr, reload, busy, setBusy }: ControlProps) {
  const t = useT();
  const [style, setStyle] = React.useState<MergeStyle>("merge");
  const [dropBranch, setDropBranch] = React.useState(true);
  const styles: { id: MergeStyle; label: MessageKey; hint: MessageKey; ok: boolean }[] = [
    { id: "merge", label: "git.merge.style.merge", hint: "git.merge.hint.merge", ok: true },
    { id: "squash", label: "git.merge.style.squash", hint: "git.merge.hint.squash", ok: true },
    { id: "fast-forward", label: "git.merge.style.ff", hint: "git.merge.hint.ff", ok: pr.fast_forward },
  ];
  const chosen = styles.find((s) => s.id === style) ?? styles[0];
  const merge = () => {
    setBusy(true);
    git.merge(repo.owner.login, repo.name, pr.number, { style, head_commit_id: pr.head.sha, delete_branch: dropBranch }).then(
      () => {
        setBusy(false);
        toast.success(t("git.merge.doneToast", { number: pr.number }));
        reload();
      },
      (err: unknown) => {
        setBusy(false);
        failed(t("git.merge.failed"), err);
        if (err instanceof GitError && err.status === 409) reload();
      },
    );
  };
  return (
    <div className="flex flex-col gap-3">
      <Hint text={chosen === undefined ? "" : t(chosen.hint)} focusable={false}>
        <ToggleGroup value={style} onValueChange={(v) => setStyle(v as MergeStyle)} aria-label={t("git.merge.style")}>
          {styles.map((s) => (
            <ToggleGroupItem key={s.id} value={s.id} disabled={!s.ok}>
              {t(s.label)}
            </ToggleGroupItem>
          ))}
        </ToggleGroup>
      </Hint>
      <SwitchField label={t("git.merge.deleteBranch", { branch: pr.head.ref })} checked={dropBranch} onChange={setDropBranch} />
      <div className="flex flex-wrap items-center gap-2">
        <Button disabled={busy} onClick={merge} data-merge>
          <KeylineIcon icon={GitMerge} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("git.merge.button")}
        </Button>
      </div>
    </div>
  );
}
