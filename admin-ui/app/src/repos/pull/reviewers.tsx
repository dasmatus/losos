import * as React from "react";
import { Hint } from "@/components/hint";
import { StatusDot, type DotState } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { ShieldCheck, X } from "@keyline-icons/react";
import { git, type Pull, type Repo, type Reviewer } from "../api";
import { short } from "../format";
import { failed, Person } from "../parts";
import { useLoad } from "../store";
import { useBotProgress } from "./bot";

/* Who reviews this pull request and how far each got, and a picker to ask
 * one more. Each reviewer's state is a dot; the words are its tooltip. */
export function Reviewers({ repo, pr, reload }: { repo: Repo; pr: Pull; reload: () => void }) {
  const t = useT();
  const o = repo.owner.login;
  const writer = pr.permission === "write" || pr.permission === "admin";
  const collaborators = useLoad((signal) => (writer ? git.collaborators(o, repo.name, signal).catch(() => []) : Promise.resolve([])), [o, repo.name, writer]);
  const ai = useLoad((signal) => git.aiReviewSetting(o, repo.name, signal).catch(() => null), [o, repo.name]);
  const taken = new Set([pr.user.login, ...pr.reviewers.filter((r) => r.requested).map((r) => r.login)]);
  const candidates: { login: string; label: string }[] = [
    { login: o, label: o },
    ...(collaborators.data ?? []).map((c) => ({ login: c.login, label: c.full_name || c.login })),
    ...(ai.data?.enabled === true && ai.data.available ? [{ login: ai.data.reviewer.login, label: ai.data.reviewer.full_name || ai.data.reviewer.login }] : []),
  ].filter((c, i, all) => !taken.has(c.login) && all.findIndex((x) => x.login === c.login) === i);
  const open = pr.state === "open";
  const nameOf = (login: string): string | undefined =>
    login === ai.data?.reviewer.login ? ai.data.reviewer.full_name || undefined : collaborators.data?.find((c) => c.login === login)?.full_name || undefined;
  const title = <h3 className="self-start text-[13px] font-semibold">{t("git.reviewer.title")}</h3>;
  return (
    <section className="flex flex-col gap-3" data-reviewers>
      {pr.reviewers.length === 0 ? <Hint text={t("git.reviewer.none")}>{title}</Hint> : title}
      {pr.reviewers.length > 0 && (
        <ul className="flex flex-col gap-2.5">
          {pr.reviewers.map((r) => (
            <ReviewerRow key={r.login} repo={repo} pr={pr} reviewer={r} name={nameOf(r.login)} canDrop={writer && open && r.requested} reload={reload} />
          ))}
        </ul>
      )}
      {writer && open && candidates.length > 0 && <AskReviewer repo={repo} pr={pr} candidates={candidates} reload={reload} />}
    </section>
  );
}

function AskReviewer({ repo, pr, candidates, reload }: { repo: Repo; pr: Pull; candidates: { login: string; label: string }[]; reload: () => void }) {
  const t = useT();
  const [pick, setPick] = React.useState("");
  const chosen = pick !== "" ? pick : (candidates[0]?.login ?? "");
  const ask = (e: React.FormEvent) => {
    e.preventDefault();
    if (chosen === "") return;
    git.requestReviewers(repo.owner.login, repo.name, pr.number, [chosen]).then(
      () => {
        setPick("");
        reload();
      },
      (err: unknown) => failed(t("git.reviewer.askFailed"), err),
    );
  };
  return (
    <form className="flex items-center gap-2" onSubmit={ask}>
      <NativeSelect aria-label={t("git.reviewer.who")} value={chosen} onChange={(e) => setPick(e.target.value)} className="min-w-0 flex-1">
        {candidates.map((c) => (
          <NativeSelectOption key={c.login} value={c.login}>
            {c.label}
          </NativeSelectOption>
        ))}
      </NativeSelect>
      <Button type="submit" size="sm" variant="secondary">
        {t("git.reviewer.ask")}
      </Button>
    </form>
  );
}

/* Where a requested reviewer stands, as words and a dot. */
function reviewerLook(state: Reviewer["state"]): { key: MessageKey; dot: DotState } {
  if (state === "approved") return { key: "git.reviewer.approved", dot: "ok" };
  if (state === "changes_requested") return { key: "git.reviewer.changes", dot: "crit" };
  if (state === "commented") return { key: "git.reviewer.commented", dot: "idle" };
  return { key: "git.reviewer.waiting", dot: "pending" };
}

type RowProps = { repo: Repo; pr: Pull; reviewer: Reviewer; name: string | undefined; canDrop: boolean; reload: () => void };

function ReviewerRow({ repo, pr, reviewer, name, canDrop, reload }: RowProps) {
  const t = useT();
  const s = reviewerLook(reviewer.state);
  const bot = reviewer.is_bot === true;
  const progress = useBotProgress(repo, pr, bot);
  const stale = reviewer.commit_id != null && pr.head.sha !== null && reviewer.commit_id !== pr.head.sha && reviewer.state !== "requested";
  const about = [t(s.key), stale ? t("git.reviewer.earlier", { sha: short(reviewer.commit_id) }) : null, progress?.line ?? null]
    .filter((x) => x !== null)
    .join(" · ");
  const drop = () => git.dropReviewer(repo.owner.login, repo.name, pr.number, reviewer.login).then(reload, (err: unknown) => failed(t("git.reviewer.askFailed"), err));
  return (
    <li className="flex items-center gap-2" data-reviewer={reviewer.login}>
      <Hint text={about} silent>
        <span className="inline-flex size-4 shrink-0 items-center justify-center" role="status" {...(progress !== null ? { "data-bot-status": progress.state } : {})}>
          <StatusDot state={s.dot} />
          <span className="sr-only">{about}</span>
        </span>
      </Hint>
      <Person login={reviewer.login} {...(name !== undefined ? { name } : {})} bot={bot} className="min-w-0 flex-1 text-[13px]" />
      {reviewer.code_owner === true && (
        <Hint text={t("gitReview.codeOwner")} silent>
          <span className="inline-flex size-6 shrink-0 items-center justify-center" data-code-owner>
            <KeylineIcon icon={ShieldCheck} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <span className="sr-only">{t("gitReview.codeOwner")}</span>
          </span>
        </Hint>
      )}
      {canDrop && (
        <Button variant="ghost" size="icon-xs" className="text-ink" aria-label={t("git.reviewer.drop", { name: reviewer.login })} onClick={drop}>
          <KeylineIcon icon={X} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
      )}
    </li>
  );
}
