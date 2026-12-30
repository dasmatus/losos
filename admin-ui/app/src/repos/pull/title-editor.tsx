import * as React from "react";
import { Button } from "@/components/ui/button";
import { Field, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { SquarePen } from "@keyline-icons/react";
import { git, type Pull, type Repo, type User } from "../api";
import { BranchPicker, failed } from "../parts";
import { ask } from "../questions";
import { useMe } from "../store";
import { useReadAside } from "../use-read";

/** The author and people who may push change a pull request until it is
 *  merged. */
export function mayEdit(pr: Pull, me: User | null): boolean {
  const writer = pr.permission === "write" || pr.permission === "admin";
  return me !== null && !pr.merged && (writer || me.login === pr.user.login);
}

type Props = { repo: Repo; pr: Pull; reload: () => void };

/** The title with a button that turns it into a form for the title and the
 *  branch it goes into. */
export function TitleEditor({ repo, pr, reload, children }: Props & { children: React.ReactNode }) {
  const t = useT();
  const me = useMe();
  const [editing, setEditing] = React.useState(false);
  if (editing) return <TitleForm repo={repo} pr={pr} reload={reload} onClose={() => setEditing(false)} />;
  return (
    <div className="flex items-start gap-2">
      {children}
      {mayEdit(pr, me) && (
        <Button variant="ghost" size="icon-xs" className="shrink-0 text-ink" aria-label={t("gitTalk.title.edit")} onClick={() => setEditing(true)}>
          <KeylineIcon icon={SquarePen} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
      )}
    </div>
  );
}

function TitleForm({ repo, pr, reload, onClose }: Props & { onClose: () => void }) {
  const t = useT();
  const id = React.useId();
  const o = repo.owner.login;
  const [title, setTitle] = React.useState(pr.title);
  const [base, setBase] = React.useState(pr.base.ref);
  const [busy, setBusy] = React.useState(false);
  const branches = useReadAside(ask.branches(o, repo.name));
  const cannot = busy || title.trim() === "";
  const save = (e: React.FormEvent) => {
    e.preventDefault();
    if (cannot) return;
    setBusy(true);
    const input = { ...(title.trim() !== pr.title ? { title: title.trim() } : {}), ...(base !== pr.base.ref ? { base } : {}) };
    git.editPull(o, repo.name, pr.number, input).then(
      () => {
        onClose();
        reload();
      },
      (err: unknown) => {
        setBusy(false);
        failed(t("gitTalk.saveFailed"), err);
      },
    );
  };
  return (
    <form className="flex flex-wrap items-end gap-3" onSubmit={save} data-title-form>
      <Field className="min-w-64 flex-1">
        <FieldLabel htmlFor={id}>{t("git.compare.prTitle")}</FieldLabel>
        <Input id={id} value={title} onChange={(e) => setTitle(e.target.value)} autoFocus />
      </Field>
      <Field className="w-auto">
        <FieldLabel>{t("git.compare.base")}</FieldLabel>
        <BranchPicker
          branches={(branches.data ?? []).filter((b) => b.name !== pr.head.ref)}
          value={base}
          label={t("git.compare.base")}
          onChange={setBase}
        />
      </Field>
      <div className="flex gap-2">
        <Button type="button" variant="secondary" onClick={onClose}>
          {t("git.cancel")}
        </Button>
        <Button type="submit" disabled={cannot}>
          {t("gitTalk.save")}
        </Button>
      </div>
    </form>
  );
}
