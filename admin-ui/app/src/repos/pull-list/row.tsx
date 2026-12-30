import { Link } from "react-router-dom";
import { Hint } from "@/components/hint";
import { PersonAvatar } from "@/components/person";
import { ago } from "@/home/load";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useLocale, useT } from "@/lib/i18n-react";
import { CircleDot, GitMerge, GitPullRequest, GitPullRequestClosed, GitPullRequestDraft, MessageSquare } from "@keyline-icons/react";
import { whenFull } from "../format";
import { gp } from "../paths";
import { useFaces } from "../store";
import { isDraft } from "../talk-api";
import type { Label } from "../tracker/api";
import { LabelChip } from "../tracker/parts";
import type { ListedPull } from "./api";
import { ChecksMark, Mark, ReviewMark, StackMark } from "./marks";

/* One pull request in the list: its title and labels, then its number,
 * author, age, stack, checks and review, with what hangs on it at the end. */

type Look = { icon: IconComponent; tone: string; name: MessageKey; when: MessageKey; at: string };

function look(pull: ListedPull): Look {
  if (pull.pull_request?.merged === true) {
    return { icon: GitMerge, tone: "text-accent", name: "git.pull.merged", when: "gitPulls.mergedWhen", at: pull.closed_at ?? pull.updated_at };
  }
  if (pull.state === "closed") {
    return { icon: GitPullRequestClosed, tone: "text-crit", name: "git.pull.closed", when: "gitPulls.closedWhen", at: pull.closed_at ?? pull.updated_at };
  }
  if (isDraft(pull)) return { icon: GitPullRequestDraft, tone: "text-ink", name: "gitTalk.draft.badge", when: "git.pulls.opened", at: pull.created_at };
  return { icon: GitPullRequest, tone: "text-ok", name: "git.pull.open", when: "git.pulls.opened", at: pull.created_at };
}

/** A label of the repository; one from GitHub has no `#` before its colour. */
function chip(label: Label): Label {
  return /^[0-9a-f]{6}$/i.test(label.color) ? { ...label, color: `#${label.color}` } : label;
}

export function PullRow({ pull, base }: { pull: ListedPull; base: string }) {
  const t = useT();
  const locale = useLocale();
  const author = useFaces()(pull.user.login);
  const { icon, tone, name, when, at } = look(pull);
  const about = pull.overview;
  const branches = pull.pull_request?.head == null ? null : `${pull.pull_request.base ?? ""} ← ${pull.pull_request.head}`;
  const title = (
    <Link to={gp(`${base}/pulls/${pull.number}`)} className="min-w-0 text-[14px] font-medium break-words text-ink hover:underline">
      {pull.title}
    </Link>
  );
  return (
    <li className="flex items-start gap-2.5 border-b border-hair px-3.5 py-2.5 last:border-b-0 hover:bg-sunk" data-pull={pull.number}>
      <Hint text={t(name)} silent>
        <span className="mt-0.5 inline-flex shrink-0">
          <KeylineIcon icon={icon} size={16} strokeWidth={1.6} color="currentColor" className={tone} aria-hidden="true" />
          <span className="sr-only">{t(name)}</span>
        </span>
      </Hint>
      <div className="flex min-w-0 flex-1 flex-col gap-1">
        <div className="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1 [&_[data-slot=badge]]:text-ink">
          {branches === null ? title : <Hint text={branches} focusable={false}>{title}</Hint>}
          {pull.labels.map((l) => (
            <LabelChip key={l.id} label={chip(l)} />
          ))}
        </div>
        <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-[12.5px] text-ink">
          <span>
            <span className="tabular-nums">#{pull.number}</span> · {author.displayName || pull.user.login} ·{" "}
            <Hint text={whenFull(at)} focusable={false}>
              <time dateTime={at}>{t(when, { when: ago(Date.parse(at), locale) })}</time>
            </Hint>
          </span>
          {about?.stack != null && <StackMark stack={about.stack} />}
          {about?.checks != null && <ChecksMark checks={about.checks} />}
          {about?.review != null && <ReviewMark state={about.review} />}
        </div>
      </div>
      <Hanging pull={pull} />
    </li>
  );
}

/** Linked issues, comments and who has it; nothing for a zero. */
function Hanging({ pull }: { pull: ListedPull }) {
  const t = useT();
  const faces = useFaces();
  const people = pull.assignees.map((a) => faces(a.login));
  const linked = pull.overview?.linked_issues ?? 0;
  const comments = pull.overview?.comments ?? 0;
  return (
    <div className="flex min-h-6 shrink-0 items-center gap-3 text-[12.5px] text-ink">
      {linked > 0 && <Mark name="linked" icon={CircleDot} text={String(linked)} hint={t("gitPulls.linked", { count: linked })} />}
      {comments > 0 && <Mark name="comments" icon={MessageSquare} text={String(comments)} hint={t("gitPulls.comments", { count: comments })} />}
      {people.length > 0 && (
        <Hint text={t("gitPulls.assigned", { names: people.map((p) => p.displayName || p.name).join(", ") })}>
          <span className="flex -space-x-1.5" data-assignees>
            {people.slice(0, 3).map((p) => (
              <PersonAvatar key={p.name} person={p} size="xs" />
            ))}
          </span>
        </Hint>
      )}
    </div>
  );
}
