import { Hint } from "@/components/hint";
import { Disclosure } from "@/components/ui/disclosure";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { Pull, Repo } from "../api";
import { checksLook, Mark, type Outcome } from "../pull-list/marks";
import { ask } from "../questions";
import { useReadCard } from "../use-read";
import { type Check, type CheckGroup, checkGroups } from "./check-groups";

/** What a commit's checks add up to, by the outcome that matters most. */
export function checksWords(outcome: Outcome): MessageKey {
  if (outcome === "cancelled") return "gitChecks.cancelled";
  if (outcome === "skipped") return "gitChecks.skipped";
  return `git.checks.${outcome}`;
}

/* The commit statuses on the head commit, in groups by how they ended. A
 * long list starts with only its failed checks open, so that the merge box
 * below it stays in sight. */
export function ChecksBox({ repo, pr }: { repo: Repo; pr: Pull }) {
  return pr.head.sha === null ? null : <ChecksOf repo={repo} sha={pr.head.sha} />;
}

function ChecksOf({ repo, sha }: { repo: Repo; sha: string }) {
  const t = useT();
  const checks = useReadCard(ask.checks(repo.owner.login, repo.name, sha));
  const groups = checkGroups(checks?.statuses ?? []);
  const worst = groups[0]?.outcome;
  if (checks === null || worst === undefined) return null;
  const total = checks.statuses.length;
  const passed = groups.find((g) => g.outcome === "success")?.checks.length ?? 0;
  return (
    <section className="flex flex-col gap-2.5 rounded-card border border-line bg-surface px-4 py-3" data-checks={worst}>
      <div className="flex items-center gap-2 text-[13px]">
        <h3 className="min-w-0 flex-1 font-semibold">{t(checksWords(worst))}</h3>
        <Mark name="checks" {...checksLook(worst)} text={`${passed}/${total}`} hint={t("gitPulls.checks.of", { passed, total })} />
      </div>
      {groups.map((group) => (
        <Group key={group.outcome} group={group} open={group.outcome === "failure" || total <= 5} />
      ))}
    </section>
  );
}

function Group({ group: { outcome, checks }, open }: { group: CheckGroup; open: boolean }) {
  const t = useT();
  const title = (
    <span className="tabular-nums">
      {t(`gitPulls.checks.${outcome}`)} {checks.length}
    </span>
  );
  return (
    <Disclosure title={title} defaultOpen={open} data-check-group={outcome}>
      <ul className="flex flex-col gap-1.5 pt-1.5 pl-5">
        {checks.map((check) => (
          <Row key={check.context} check={check} outcome={outcome} />
        ))}
      </ul>
    </Disclosure>
  );
}

function Row({ check, outcome }: { check: Check; outcome: Outcome }) {
  const t = useT();
  const { icon, tone } = checksLook(outcome);
  const name = <span className="min-w-0 break-words font-medium text-ink">{check.context}</span>;
  return (
    <li className="flex items-center gap-2 text-[12.5px]">
      <KeylineIcon icon={icon} size={14} strokeWidth={1.7} color="currentColor" className={cn("shrink-0", tone)} aria-hidden="true" />
      {check.description === "" ? name : <Hint text={check.description}>{name}</Hint>}
      {check.targetUrl !== null && check.targetUrl !== "" && (
        <a href={check.targetUrl} className="ml-auto shrink-0 text-accent hover:underline" rel="noreferrer noopener">
          {t("git.checks.details")}
        </a>
      )}
    </li>
  );
}
