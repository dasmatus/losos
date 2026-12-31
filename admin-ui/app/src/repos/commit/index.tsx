import { Link, useParams, useSearchParams } from "react-router-dom";
import { Hint } from "@/components/hint";
import { Button, buttonVariants } from "@/components/ui/button";
import { toast } from "@/components/ui/toast";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { ArrowLeft, Copy, Folder } from "@keyline-icons/react";
import type { Repo } from "../api";
import { DiffFiles } from "../diff";
import { whenFull } from "../format";
import { ErrorAlert, RepoHeader, Sha, WithRepo } from "../parts";
import { ask } from "../questions";
import { notFound } from "../store";
import { useRead } from "../use-read";
import { commitAddress, commitsAddress, filesAddress } from "./address";
import type { CommitPage } from "./api";
import { GoBack } from "./go-back";

/* One commit: who made it and when, every line it changed, the files as
 * they were at it, and taking the branch back to it. */

export function CommitView() {
  return <WithRepo>{(repo) => <OneCommit repo={repo} />}</WithRepo>;
}

function OneCommit({ repo }: { repo: Repo }) {
  const t = useT();
  const { sha = "" } = useParams();
  const [params] = useSearchParams();
  const branch = params.get("ref") ?? "";
  const commit = useRead(ask.commit(repo.owner.login, repo.name, sha, branch));
  return (
    <div className="flex flex-col gap-4">
      <RepoHeader repo={repo} />
      <Link to={commitsAddress(repo, branch)} className={buttonVariants({ variant: "ghost", size: "sm", className: "self-start" })} data-all-commits>
        <KeylineIcon icon={ArrowLeft} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("git.nav.commits")}
      </Link>
      {notFound(commit.error) ? (
        <p className="text-[13px] text-ink">{t("gitCommit.none")}</p>
      ) : commit.data === null ? (
        <ErrorAlert error={commit.error} />
      ) : (
        <Shown key={commit.data.sha} repo={repo} commit={commit.data} from={branch} reload={() => void commit.reload()} />
      )}
    </div>
  );
}

type ShownProps = { repo: Repo; commit: CommitPage; from: string; reload: () => void };

function Shown({ repo, commit, from, reload }: ShownProps) {
  const t = useT();
  const { branch } = commit;
  const ends = { owner: repo.owner.login, repo: repo.name, base: commit.parents[0] ?? null, head: commit.sha };
  return (
    <>
      <section className="flex flex-col gap-3 rounded-card border border-line bg-surface p-4" data-commit={commit.sha}>
        <div className="flex flex-wrap items-start gap-x-4 gap-y-2">
          <h2 className="min-w-0 flex-1 basis-72 text-[15px] font-semibold tracking-tight wrap-anywhere">{commit.subject}</h2>
          <div className="flex flex-wrap items-center gap-2">
            <Link to={filesAddress(repo, commit.sha)} className={buttonVariants({ variant: "secondary", size: "sm" })} data-files-then>
              <KeylineIcon icon={Folder} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              {t("gitCommit.files")}
            </Link>
            {branch !== null && branch.ahead_by > 0 && repo.permissions.push && <GoBack repo={repo} commit={commit} branch={branch} reload={reload} />}
          </div>
        </div>
        {commit.body !== "" && <p className="text-[13.5px] whitespace-pre-wrap text-ink wrap-anywhere">{commit.body}</p>}
        <Facts repo={repo} commit={commit} from={from} />
      </section>
      {commit.files.length === 0 ? <p className="text-[13px] text-ink">{t("gitCommit.noChanges")}</p> : <DiffFiles files={commit.files} ends={ends} />}
    </>
  );
}

function Facts({ repo, commit, from }: Omit<ShownProps, "reload">) {
  const t = useT();
  const { parents } = commit;
  const label = <span>{t("gitCommit.parents", { count: parents.length })}</span>;
  return (
    <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-[13px] text-ink">
      <Hint text={commit.author.email}>
        <span className="font-medium">{commit.author.name}</span>
      </Hint>
      <span>{whenFull(commit.date)}</span>
      <CopyId sha={commit.sha} />
      {parents.length > 0 && (
        <span className="flex items-center gap-2" data-parents>
          {parents.length > 1 ? <Hint text={t("gitCommit.merge")}>{label}</Hint> : label}
          {parents.map((sha) => (
            <Link key={sha} to={commitAddress(repo, sha, from)} className="hover:underline">
              <Sha sha={sha} />
            </Link>
          ))}
        </span>
      )}
    </div>
  );
}

function CopyId({ sha }: { sha: string }) {
  const t = useT();
  const copy = () =>
    void navigator.clipboard.writeText(sha).then(
      () => toast.success(t("gitCommit.copied")),
      () => toast.status(sha),
    );
  return (
    <span className="flex items-center gap-1">
      <Sha sha={sha} />
      <Button variant="ghost" size="icon-xs" aria-label={t("gitCommit.copy")} onClick={copy}>
        <KeylineIcon icon={Copy} size={13} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </Button>
    </span>
  );
}
