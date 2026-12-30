import { Link } from "react-router-dom";
import { Hint } from "@/components/hint";
import { PageTitle } from "@/components/page-header";
import type { Repo } from "./api";
import { gp } from "./paths";
import { useFaces } from "./store";

/** Whose repository it is and its name. The owner of the box is named by
 *  their username; the address keeps their account, `notshared`. */
export function RepoTitle({ repo }: { repo: Repo }) {
  const username = useFaces()(repo.owner.login).name;
  return (
    <PageTitle className="flex min-w-0 items-center gap-1.5">
      <Link to={gp("/")} className="truncate font-normal text-ink">
        {username}
      </Link>
      <span className="text-ink">/</span>
      {repo.description !== "" ? (
        <Hint text={repo.description} focusable={false} forward>
          <Link to={gp(`/${repo.owner.login}/${repo.name}`)} className="truncate hover:underline">
            {repo.name}
          </Link>
        </Hint>
      ) : (
        <Link to={gp(`/${repo.owner.login}/${repo.name}`)} className="truncate hover:underline">
          {repo.name}
        </Link>
      )}
    </PageTitle>
  );
}
