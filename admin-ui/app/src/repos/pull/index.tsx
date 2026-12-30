import * as React from "react";
import { useParams } from "react-router-dom";
import { useT } from "@/lib/i18n-react";
import { git, type LineComment, type NewLine, type Pull, type Repo } from "../api";
import { threads, type ReviewHooks } from "../diff";
import { ErrorAlert, failed, NotFound, RepoHeader, WithRepo } from "../parts";
import { ask } from "../questions";
import { PullRefs } from "../refs-context";
import { notFound, useMe } from "../store";
import { talk } from "../talk-api";
import { reread, useRead, useReadCard } from "../use-read";
import { Conversation } from "./conversation";
import { FilesTab, PullCommits } from "./files";
import { PullHeader, type PullTab } from "./header";

/* One pull request: what it is about and who said what (Conversation), its
 * commits, and its changes with the line comments (Files changed). The
 * reviewers, the checks and the merge box sit beside the conversation. */

export type { PullTab };

export function PullView({ tab }: { tab: PullTab }) {
  return <WithRepo>{(repo) => <PullPage repo={repo} tab={tab} />}</WithRepo>;
}

function PullPage({ repo, tab }: { repo: Repo; tab: PullTab }) {
  const { number = "" } = useParams();
  const n = Number(number);
  return Number.isInteger(n) && n > 0 ? <OnePull repo={repo} number={n} tab={tab} /> : <NotFound />;
}

function OnePull({ repo, number, tab }: { repo: Repo; number: number; tab: PullTab }) {
  const at = [repo.owner.login, repo.name, number] as const;
  const pull = useRead(ask.pull(...at));
  const lines = useRead(ask.lines(...at));
  useReadCard(ask.markdown());
  if (notFound(pull.error)) return <NotFound />;
  if (pull.data === null) return <ErrorAlert error={pull.error} />;
  // A review, a comment and a push move more than the pull request itself.
  const reload = () => reread(ask.pull(...at), ask.comments(...at), ask.reviews(...at), ask.pullCommits(...at), ask.pullFiles(...at));
  return (
    <PullRefs repo={`${repo.owner.login}/${repo.name}`} number={number}>
      <PullBody repo={repo} pr={pull.data} reload={reload} lines={lines.data ?? []} reloadLines={lines.reload} tab={tab} />
    </PullRefs>
  );
}

type BodyProps = { repo: Repo; pr: Pull; reload: () => void; lines: readonly LineComment[]; reloadLines: () => void; tab: PullTab };

function PullBody({ repo, pr, reload, lines, reloadLines, tab }: BodyProps) {
  const o = repo.owner.login;
  const [pending, setPending] = React.useState<NewLine[]>([]);
  const hooks = useReviewHooks({ repo, pr, reload, lines, reloadLines, pending, setPending });
  return (
    <div className="flex flex-col gap-4">
      <RepoHeader repo={repo} />
      <div className="flex flex-col gap-4" data-pull-page>
        <PullHeader repo={repo} pr={pr} reload={reload} base={`/${o}/${repo.name}/pulls/${pr.number}`} tab={tab} />
        {tab === "conversation" && <Conversation repo={repo} pr={pr} reload={reload} lines={lines} hooks={hooks} />}
        {tab === "commits" && <PullCommits repo={repo} pr={pr} />}
        {tab === "files" && (
        <FilesTab
          repo={repo}
          pr={pr}
          hooks={hooks}
          pending={pending}
          clearPending={() => setPending([])}
          reload={() => {
            reload();
            reloadLines();
          }}
        />
        )}
      </div>
    </div>
  );
}

type HookArgs = Omit<BodyProps, "tab"> & { pending: NewLine[]; setPending: React.Dispatch<React.SetStateAction<NewLine[]>> };

/** What the diff needs to add, answer and resolve line comments. */
function useReviewHooks({ repo, pr, reload, lines, reloadLines, pending, setPending }: HookArgs): ReviewHooks {
  const t = useT();
  const me = useMe();
  const o = repo.owner.login;
  const reportingFailure = async (work: () => Promise<void>) => {
    try {
      await work();
    } catch (err) {
      failed(t("git.review.failed"), err);
      throw err;
    }
  };
  return {
    threads: threads(lines),
    pending,
    addPending: (c) => setPending((p) => [...p, c]),
    dropPending: (i) => setPending((p) => p.filter((_, j) => j !== i)),
    commentNow: (c) =>
      reportingFailure(async () => {
        await git.review(o, repo.name, pr.number, { event: "COMMENT", body: "", commit_id: pr.head.sha, comments: [c] });
        reloadLines();
        reload();
      }),
    reply: (to, body) =>
      reportingFailure(async () => {
        await git.reply(o, repo.name, pr.number, to, body);
        reloadLines();
      }),
    resolve: (id, resolved) =>
      reportingFailure(async () => {
        await git.resolve(o, repo.name, id, resolved);
        reloadLines();
      }),
    words: (c) => ({
      ...(c.user.login === me?.login ? { edit: (body: string) => talk.editLine(o, repo.name, c.id, body).then(reloadLines) } : {}),
      ...(c.user.login === me?.login || pr.permission === "admin" ? { remove: () => talk.deleteLine(o, repo.name, c.id).then(reloadLines) } : {}),
    }),
    canComment: me !== null && pr.permission !== "none",
  };
}
