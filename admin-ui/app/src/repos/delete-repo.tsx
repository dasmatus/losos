import * as React from "react";
import { useNavigate } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { toast } from "@/components/ui/toast";
import { repoDelete } from "@/graph/repos/repos";
import { useT } from "@/lib/i18n-react";
import { PaneSection } from "@/screens/settings/rows";
import type { Repo } from "./api";
import { explain } from "./parts";
import { gp } from "./paths";
import { ask } from "./questions";
import { useFaces } from "./store";
import { reread } from "./use-read";

/** The last thing in a repository's settings: deleting it. */
export function DeleteRepoSetting({ repo }: { repo: Repo }) {
  const t = useT();
  const id = React.useId();
  const [open, setOpen] = React.useState(false);
  return (
    <PaneSection title={t("gitDelete.title")}>
      <div className="flex rounded-card border border-line bg-surface p-4">
        <Button variant="destructive" onClick={() => setOpen(true)} data-delete-repo>
          {t("gitDelete.open")}
        </Button>
      </div>
      <Dialog open={open} onOpenChange={setOpen} labelledBy={`${id}-title`} describedBy={`${id}-what`}>
        {open && <DeleteForm id={id} repo={repo} close={() => setOpen(false)} />}
      </Dialog>
    </PaneSection>
  );
}

/** Asks for the repository's name, since nothing brings it back. */
function DeleteForm({ id, repo, close }: { id: string; repo: Repo; close: () => void }) {
  const t = useT();
  const navigate = useNavigate();
  const { name: owner } = useFaces()(repo.owner.login);
  const [typed, setTyped] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const cannot = busy || typed.trim() !== repo.name;
  const submit = (event: React.FormEvent) => {
    event.preventDefault();
    if (cannot) return;
    setBusy(true);
    setError(null);
    repoDelete({ owner: repo.owner.login, repo: repo.name }).then(
      async () => {
        toast.success(t("gitDelete.done", { repo: repo.name }));
        // The next page draws the list and the boards without it.
        await reread(ask.mine(), ask.home());
        navigate(gp("/"), { replace: true });
      },
      (err: unknown) => {
        setBusy(false);
        setError(explain(err));
      },
    );
  };
  return (
    <form onSubmit={submit} data-delete-repo-form>
      <DialogHeader>
        <DialogTitle id={`${id}-title`}>{t("gitDelete.ask", { repo: `${owner} / ${repo.name}` })}</DialogTitle>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-4">
        <p id={`${id}-what`}>{t("gitDelete.what")}</p>
        <Field invalid={error !== null}>
          <FieldLabel htmlFor={`${id}-name`}>{t("gitDelete.type", { name: repo.name })}</FieldLabel>
          <Input id={`${id}-name`} value={typed} autoComplete="off" autoCapitalize="none" spellCheck={false} onChange={(e) => setTyped(e.target.value)} />
          {error !== null && <FieldError>{error}</FieldError>}
        </Field>
      </DialogBody>
      <DialogFooter>
        <Button type="button" variant="secondary" onClick={close}>
          {t("git.cancel")}
        </Button>
        <Button type="submit" variant="destructive" disabled={cannot}>
          {t("gitDelete.go")}
        </Button>
      </DialogFooter>
    </form>
  );
}
