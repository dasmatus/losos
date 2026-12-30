import { Link } from "react-router-dom";
import { Hint } from "@/components/hint";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Alert as AlertIcon, CircleCheck, GitMerge, MessageSquare } from "@keyline-icons/react";
import { git, type Comment, type LineComment, type Pull, type Repo, type Review } from "../api";
import type { ReviewHooks } from "../diff";
import { short, whenFull } from "../format";
import { Markdown } from "../markdown";
import { Person } from "../parts";
import { gp } from "../paths";
import { ask } from "../questions";
import { useMe } from "../store";
import { talk } from "../talk-api";
import { useRead } from "../use-read";
import { ChecksBox } from "./checks";
import { CommentCard, CommentComposer } from "./comment";
import { MergeBox } from "./merge";
import { Reviewers } from "./reviewers";
import { Assignees, Closes, Labels } from "./side";
import { StackList } from "./stack";
import { mayEdit } from "./title-editor";
import type { WordsActions } from "./words";

type Event =
  | { kind: "comment"; at: string; comment: Comment }
  | { kind: "review"; at: string; review: Review; lines: number }
  | { kind: "merged"; at: string };

type Props = { repo: Repo; pr: Pull; reload: () => void; lines: readonly LineComment[]; hooks: ReviewHooks };

/* The description, then comments, reviews and the merge in time order, the
 * checks, the merge box and a composer; the reviewers sit beside them. */
export function Conversation({ repo, pr, reload, lines, hooks }: Props) {
  const t = useT();
  const me = useMe();
  const o = repo.owner.login;
  const comments = useRead(ask.comments(o, repo.name, pr.number));
  const reviews = useRead(ask.reviews(o, repo.name, pr.number));
  const events: Event[] = [
    ...(comments.data ?? []).map((c): Event => ({ kind: "comment", at: c.created_at, comment: c })),
    ...(reviews.data ?? []).map((r): Event => ({ kind: "review", at: r.submitted_at, review: r, lines: lines.filter((l) => l.review_id === r.id).length })),
    ...(pr.merged && pr.merged_at !== null ? [{ kind: "merged", at: pr.merged_at } as Event] : []),
  ].sort((a, b) => a.at.localeCompare(b.at));
  const open = hooks.threads.filter((th) => !th.root.resolved).length;
  const send = async (body: string) => {
    await git.comment(o, repo.name, pr.number, body);
    reload();
  };
  const words = (c: Comment): WordsActions => {
    const own = c.user.login === me?.login;
    return {
      ...(own ? { edit: (body: string) => talk.editComment(o, repo.name, c.id, body).then(reload) } : {}),
      ...(own || pr.permission === "admin" ? { remove: () => talk.deleteComment(o, repo.name, c.id).then(reload) } : {}),
    };
  };
  return (
    <div className="grid gap-6 md:grid-cols-[minmax(0,1fr)_16rem]">
      <div className="flex min-w-0 flex-col gap-4">
        <CommentCard login={pr.user.login} at={pr.created_at} body={pr.body} empty={t("git.pull.noDescription")} actions={{ ...(mayEdit(pr, me) ? { edit: (body) => git.editPull(o, repo.name, pr.number, { body }).then(reload) } : {}) }} />
        {events.map((ev, i) => (
          <EventView key={ev.kind === "comment" ? `c${ev.comment.id}` : i} event={ev} pr={pr} repo={repo} words={words} />
        ))}
        {open > 0 && (
          <Link to={gp(`/${o}/${repo.name}/pulls/${pr.number}/files`)} className="text-[13px] text-accent hover:underline">
            {t("git.pull.openThreads", { count: open })}
          </Link>
        )}
        <ChecksBox repo={repo} pr={pr} />
        <MergeBox repo={repo} pr={pr} reload={reload} />
        {hooks.canComment && <CommentComposer onSend={send} />}
      </div>
      <aside className="flex flex-col gap-5">
        <Reviewers repo={repo} pr={pr} reload={reload} />
        <Assignees repo={repo} pr={pr} reload={reload} />
        <Labels repo={repo} pr={pr} reload={reload} />
        <Closes pr={pr} />
        <StackList repo={repo} pr={pr} />
      </aside>
    </div>
  );
}

/* A review's verdict as words, an icon and a colour. */
function verdict(state: Review["state"]): { key: MessageKey; icon: typeof CircleCheck; tone: string } {
  if (state === "approved") return { key: "git.review.event.approved", icon: CircleCheck, tone: "text-ok" };
  if (state === "changes_requested") return { key: "git.review.event.changes", icon: AlertIcon, tone: "text-crit" };
  return { key: "git.review.event.commented", icon: MessageSquare, tone: "text-ink" };
}

function EventView({ event, pr, repo, words }: { event: Event; pr: Pull; repo: Repo; words: (comment: Comment) => WordsActions }) {
  const t = useT();
  if (event.kind === "comment") {
    const c = event.comment;
    return <CommentCard login={c.user.login} at={c.created_at} edited={c.edited_at ?? null} body={c.body} actions={words(c)} />;
  }
  if (event.kind === "merged") {
    const commit = pr.merge_commit_sha === null ? "" : `${short(pr.merge_commit_sha)} · `;
    return (
      <div className="flex flex-wrap items-center gap-2 px-1 text-[13px] text-ink" data-event="merged">
        <KeylineIcon icon={GitMerge} size={16} strokeWidth={1.5} color="currentColor" className="text-accent" aria-hidden="true" />
        {pr.merged_by !== null && <Person login={pr.merged_by.login} />}
        <Hint text={`${commit}${whenFull(event.at)}`}>
          <span>{t("git.pull.mergedEvent", { base: pr.base.ref })}</span>
        </Hint>
      </div>
    );
  }
  const { review } = event;
  const v = verdict(review.state);
  const files = `/${repo.owner.login}/${repo.name}/pulls/${pr.number}/files`;
  const bot = review.user.is_bot === true;
  return (
    <div className="flex flex-col gap-2" data-event="review">
      <div className="flex flex-wrap items-center gap-2 px-1 text-[13px] text-ink">
        <KeylineIcon icon={v.icon} size={16} strokeWidth={1.5} color="currentColor" className={v.tone} aria-hidden="true" />
        <Person login={review.user.login} {...(review.user.full_name != null ? { name: review.user.full_name } : {})} bot={bot} />
        <Hint text={`${short(review.commit_id)} · ${whenFull(review.submitted_at)}`}>
          <span>{t(v.key)}</span>
        </Hint>
        {event.lines > 0 && (
          <Link to={gp(files)} className="text-accent hover:underline">
            {t("git.review.lineCount", { count: event.lines })}
          </Link>
        )}
      </div>
      {review.body.trim() !== "" && (
        <div className="ml-6 rounded-card border border-line bg-surface">
          <Markdown source={review.body} className="px-4 py-3" />
        </div>
      )}
    </div>
  );
}
