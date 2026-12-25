import { me as myself } from "@/graph/repos/accounts";
import { pulls as pullsOf } from "@/graph/repos/pulls";
import { myRepos } from "@/graph/repos/repos";
import type { Issue, Repo } from "@/repos/api";
import { gp } from "@/repos/paths";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { GitPullRequest } from "@keyline-icons/react";
import { DeskCard, DeskEmpty, DeskLoading, DeskRow } from "./desk-card";
import { useLoaded } from "./load";

interface Waiting {
  repo: Repo;
  pulls: Issue[];
}

/* The repositories in LosOS Repos the person owns that have pull requests
 * open, the busiest first, each with its newest pull request. */
export function MyRepos({ count }: { count: number }) {
  const t = useT();
  const repos = useLoaded(true, (signal) => waiting(signal, count), count);
  if (repos.state === "absent") return null;
  return (
    <DeskCard
      id="repos"
      icon={GitPullRequest}
      title={t("home.desk.repos.title")}
      about={t("home.desk.repos.about")}
      more={gp("/")}
    >
      {repos.state === "loading" ? (
        <DeskLoading />
      ) : repos.value.length === 0 ? (
        <DeskEmpty text={t("home.desk.repos.none")} />
      ) : (
        <ul className="m-0 list-none p-0">
          {repos.value.map(({ repo, pulls }) => (
            <DeskRow
              key={repo.id}
              href={gp(`/${repo.owner.login}/${repo.name}/pulls`)}
              mark={<KeylineIcon icon={GitPullRequest} size={16} aria-hidden="true" />}
              title={
                <>
                  <span className="font-medium">{repo.name}</span>
                  <span className="text-muted"> · {pulls[0]?.title}</span>
                </>
              }
              side={t("home.desk.repos.open", { count: pulls.length })}
              pin={{ kind: "repo", owner: repo.owner.login, name: repo.name }}
              name={repo.name}
            />
          ))}
        </ul>
      )}
    </DeskCard>
  );
}

/** The owned repositories with open pull requests, asked of all at once. */
async function waiting(signal: AbortSignal, count: number): Promise<Waiting[]> {
  const [me, repos] = await Promise.all([myself({ signal }), myRepos<Repo[]>({ signal })]);
  const mine = repos.filter((repo) => repo.owner.login === me.login && !repo.empty).slice(0, 40);
  const asked = await Promise.all(
    mine.map(async (repo) => ({
      repo,
      pulls: await pullsOf<Issue[]>({ owner: repo.owner.login, repo: repo.name, state: "open" }, { signal }).catch(() => [] as Issue[]),
    })),
  );
  return asked
    .filter((r) => r.pulls.length > 0)
    .map((r) => ({ repo: r.repo, pulls: [...r.pulls].sort((a, b) => b.updated_at.localeCompare(a.updated_at)) }))
    .sort((a, b) => b.pulls.length - a.pulls.length || b.pulls[0]!.updated_at.localeCompare(a.pulls[0]!.updated_at))
    .slice(0, count);
}
