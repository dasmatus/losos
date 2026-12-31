import * as React from "react";
import { useNavigate } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { toast } from "@/components/ui/toast";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { History } from "@keyline-icons/react";
import { GitError, type Repo } from "../api";
import { short } from "../format";
import { failed } from "../parts";
import { ask } from "../questions";
import { reread } from "../use-read";
import { commitAddress } from "./address";
import { type BranchSince, type CommitPage, goBackTo } from "./api";

type Props = { repo: Repo; commit: CommitPage; branch: BranchSince; reload: () => void };

/** Takes the branch back to a commit: asks first, then opens the new
 *  commit that did it. */
export function GoBack({ repo, commit, branch, reload }: Props) {
  const t = useT();
  const navigate = useNavigate();
  const id = React.useId();
  const [asking, setAsking] = React.useState(false);
  const [busy, setBusy] = React.useState(false);
  const owner = repo.owner.login;
  const go = () => {
    setBusy(true);
    goBackTo(owner, repo.name, commit.sha, branch).then(
      (made) => {
        const listed = branch.name === repo.default_branch ? "" : branch.name;
        reread(ask.commits(owner, repo.name, listed), ask.branches(owner, repo.name));
        toast.success(t("gitCommit.back.done", { branch: branch.name, sha: short(commit.sha) }));
        void navigate(commitAddress(repo, made.sha, branch.name));
      },
      (err: unknown) => {
        setBusy(false);
        setAsking(false);
        failed(t("gitCommit.back.failed"), err);
        if (err instanceof GitError && err.status === 409) reload();
      },
    );
  };
  return (
    <>
      <Button size="sm" variant="secondary" onClick={() => setAsking(true)} data-go-back>
        <KeylineIcon icon={History} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        {t("gitCommit.back")}
      </Button>
      <Dialog open={asking} onOpenChange={(on: boolean) => !on && setAsking(false)} labelledBy={id}>
        <DialogHeader>
          <DialogTitle id={id}>{t("gitCommit.back.title", { branch: branch.name, sha: short(commit.sha) })}</DialogTitle>
        </DialogHeader>
        <DialogBody>
          {t("gitCommit.back.how", { branch: branch.name })} {t("gitCommit.back.kept", { count: branch.ahead_by })}
        </DialogBody>
        <DialogFooter>
          <Button variant="secondary" onClick={() => setAsking(false)}>
            {t("git.cancel")}
          </Button>
          <Button disabled={busy} onClick={go}>
            {t("gitCommit.back.go")}
          </Button>
        </DialogFooter>
      </Dialog>
    </>
  );
}
