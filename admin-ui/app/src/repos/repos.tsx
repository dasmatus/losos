import { PageHeader } from "@/components/page-header";
import * as React from "react";
import { useNavigate } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { useT } from "@/lib/i18n-react";
import { git, type Visibility } from "./api";
import { ErrorAlert, explain, VisibilityField } from "./parts";
import { ImportButton } from "./import-dialog";
import { ask } from "./questions";
import { RepoTable } from "./repo-table";
import { useVisitor } from "./store";
import { madeAnew, useRead } from "./use-read";
import { gp } from "./paths";
import { Plus } from "@keyline-icons/react";

/* The person's repositories: their own, the ones shared with them and the
 * ones the box shares with everyone on it. A visitor sees the public ones. */

export function RepoList() {
  const t = useT();
  const visitor = useVisitor();
  const repos = useRead(visitor ? ask.open() : ask.mine());
  const [creating, setCreating] = React.useState(false);
  const list = repos.data ?? [];

  return (
    <div className="flex flex-col gap-4">
      <PageHeader title={t(visitor ? "git.visitor.title" : "git.repos.title")} hint={t(visitor ? "git.visitor.summary" : "git.repos.summary")}>
        {!visitor && (
          <div className="flex flex-wrap gap-2">
            <ImportButton />
            <Button size="sm" onClick={() => setCreating(true)} data-task="new-repository">
              <KeylineIcon icon={Plus} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              {t("git.repos.new")}
            </Button>
          </div>
        )}
      </PageHeader>
      {repos.data === null ? (
        <ErrorAlert error={repos.error} />
      ) : list.length === 0 ? (
        <Empty className="min-h-64">
          <EmptyHeader>
            <EmptyTitle>{t(visitor ? "git.visitor.emptyTitle" : "git.repos.emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t(visitor ? "git.visitor.emptyBody" : "git.repos.emptyBody")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      ) : (
        <RepoTable repos={list} />
      )}
      <NewRepoDialog open={creating} onOpenChange={setCreating} />
    </div>
  );
}

function NewRepoDialog({ open, onOpenChange }: { open: boolean; onOpenChange: (open: boolean) => void }) {
  const t = useT();
  const id = React.useId();
  const navigate = useNavigate();
  const [name, setName] = React.useState("");
  const [description, setDescription] = React.useState("");
  const [visibility, setVisibility] = React.useState<Visibility>("private");
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);

  React.useEffect(() => {
    if (open) {
      setName("");
      setDescription("");
      setVisibility("private");
      setBusy(false);
      setError(null);
    }
  }, [open]);

  const trimmed = name.trim();
  return (
    <Dialog open={open} onOpenChange={onOpenChange} labelledBy={`${id}-title`} dialogClassName="w-[min(30rem,calc(100vw-2rem))]">
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (trimmed === "" || busy) return;
          setBusy(true);
          git.createRepo(trimmed, description.trim(), visibility).then(
            (repo) => {
              madeAnew(repo.owner.login, repo.name);
              onOpenChange(false);
              navigate(gp(`/${repo.owner.login}/${repo.name}`));
            },
            (err: unknown) => {
              setBusy(false);
              setError(explain(err));
            },
          );
        }}
      >
        <DialogHeader>
          <DialogTitle id={`${id}-title`}>{t("git.repos.new")}</DialogTitle>
        </DialogHeader>
        <DialogBody className="flex flex-col gap-4">
          <Field invalid={error !== null}>
            <FieldLabel htmlFor={`${id}-name`}>{t("git.repos.name")}</FieldLabel>
            <Input
              id={`${id}-name`}
              value={name}
              autoComplete="off"
              spellCheck={false}
              onChange={(e) => {
                setName(e.target.value);
                setError(null);
              }}
            />
            {error !== null && <FieldError>{error}</FieldError>}
          </Field>
          <Field>
            <FieldLabel htmlFor={`${id}-description`}>{t("git.repos.description")}</FieldLabel>
            <Textarea id={`${id}-description`} rows={2} value={description} onChange={(e) => setDescription(e.target.value)} />
          </Field>
          <VisibilityField value={visibility} onChange={setVisibility} />
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="secondary" onClick={() => onOpenChange(false)}>
            {t("git.cancel")}
          </Button>
          <Button type="submit" disabled={trimmed === "" || busy}>
            {t("git.repos.create")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}
