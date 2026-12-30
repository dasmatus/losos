import { gp } from "@/repos/paths";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { GitPullRequest } from "@keyline-icons/react";
import { DeskCard, DeskEmpty, DeskRow } from "./desk-card";
import { useCard } from "./load";
import { Reading } from "./reading";

/* The repositories in LosOS Repos the person owns that have pull requests
 * open, the busiest first, each with its newest pull request. */
export function MyRepos({ count }: { count: number }) {
  const t = useT();
  const repos = useCard("repos", true, Reading.repos)?.slice(0, count) ?? null;
  if (repos === null) return null;
  return (
    <DeskCard
      id="repos"
      icon={GitPullRequest}
      title={t("home.desk.repos.title")}
      about={t("home.desk.repos.about")}
      more={gp("/")}
    >
      {repos.length === 0 ? (
        <DeskEmpty text={t("home.desk.repos.none")} />
      ) : (
        <ul className="m-0 list-none p-0">
          {repos.map(({ repo, pulls }) => (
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
