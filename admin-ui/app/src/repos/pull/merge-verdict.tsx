import { Hint } from "@/components/hint";
import { Alert, AlertTitle } from "@/components/ui/alert";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Alert as AlertIcon, CircleCheck } from "@keyline-icons/react";
import type { Pull, Repo, Reviewer } from "../api";
import type { Outcome } from "../pull-list/marks";
import { ask } from "../questions";
import { useFaces } from "../store";
import { useReadCard } from "../use-read";
import { checkGroups } from "./check-groups";
import { checksWords } from "./checks";

type Verdict = { variant: "crit" | "warn" | "ok"; title: MessageKey; why: string };
type Props = { repo: Repo; pr: Pull; author: boolean };

/** Whether it can be merged, and what speaks against it: a conflict, a
 *  reviewer who asks for changes, a check that has not passed. */
export function MergeVerdict({ repo, pr, author }: Props) {
  // A pull request whose branch is gone has no commit, so no checks.
  return pr.head.sha === null ? <Said pr={pr} author={author} checks={null} /> : <Checked repo={repo} pr={pr} author={author} sha={pr.head.sha} />;
}

function Checked({ repo, pr, author, sha }: Props & { sha: string }) {
  const checks = useReadCard(ask.checks(repo.owner.login, repo.name, sha));
  const worst = checkGroups(checks?.statuses ?? [])[0]?.outcome ?? null;
  return <Said pr={pr} author={author} checks={worst} />;
}

function Said({ pr, author, checks }: { pr: Pull; author: boolean; checks: Outcome | null }) {
  const t = useT();
  const { variant, title, why } = useVerdict(pr, checks);
  const about = [
    why,
    pr.behind_by > 0 ? t("git.merge.behind", { count: pr.behind_by, base: pr.base.ref }) : null,
    !pr.can_merge && !author ? t("git.merge.notYours") : null,
  ]
    .filter((x) => x !== null)
    .join(" ");
  return (
    <Alert variant={variant} data-verdict={variant}>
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

function useVerdict(pr: Pull, checks: Outcome | null): Verdict {
  const t = useT();
  const faces = useFaces();
  const who = (state: Reviewer["state"]) =>
    pr.reviewers
      .filter((r) => r.state === state)
      .map((r) => faces(r.login).displayName || r.login)
      .join(", ");
  const changes = who("changes_requested");
  const approvals = who("approved");
  const reviewed = approvals === "" ? t("git.merge.noReview") : t("git.merge.approvedBy", { names: approvals });
  if (pr.conflicts.length > 0 || !pr.mergeable) {
    return { variant: "crit", title: "git.merge.conflicts", why: t("git.merge.conflictsBody", { base: pr.base.ref, head: pr.head.ref }) };
  }
  if (changes !== "") return { variant: "warn", title: "git.merge.changesRequested", why: t("git.merge.changesBy", { names: changes }) };
  if (checks === "failure" || checks === "pending" || checks === "cancelled") return { variant: "warn", title: checksWords(checks), why: reviewed };
  return { variant: "ok", title: "git.merge.clean", why: reviewed };
}
