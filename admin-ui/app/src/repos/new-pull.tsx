import * as React from "react";
import { useNavigate } from "react-router-dom";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { useT } from "@/lib/i18n-react";
import { git, type Compare, type Repo } from "./api";
import { explain } from "./parts";
import { gp } from "./paths";

type Props = { repo: Repo; head: string; base: string; compare: Compare };

/* The form that opens a pull request. The title starts as the subject of
 * the oldest commit, the description as the repository's template; what the
 * person types stays when they pick another branch. */
export function NewPullForm({ repo, head, base, compare }: Props) {
  const t = useT();
  const id = React.useId();
  const navigate = useNavigate();
  const o = repo.owner.login;
  const [typedTitle, setTitle] = React.useState<string | null>(null);
  const [typedBody, setBody] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const title = typedTitle ?? compare.commits[0]?.subject ?? head;
  const body = typedBody ?? compare.template ?? "";
  const cannot = title.trim() === "" || busy;

  const open = (draft: boolean) => {
    if (cannot) return;
    setBusy(true);
    git.createPull(o, repo.name, { title: title.trim(), body, head, base, draft }).then(
      (pr) => navigate(gp(`/${o}/${repo.name}/pulls/${pr.number}`)),
      (err: unknown) => {
        setBusy(false);
        setError(explain(err));
      },
    );
  };

  return (
    <form
      className="flex flex-col gap-3 rounded-card border border-line bg-surface p-4"
      data-new-pull
      onSubmit={(e) => {
        e.preventDefault();
        open(false);
      }}
    >
      <Field invalid={error !== null}>
        <FieldLabel htmlFor={`${id}-title`}>{t("git.compare.prTitle")}</FieldLabel>
        <Input id={`${id}-title`} value={title} onChange={(e) => setTitle(e.target.value)} />
        {error !== null && <FieldError>{error}</FieldError>}
      </Field>
      <Field>
        <FieldLabel htmlFor={`${id}-body`}>{t("git.compare.prBody")}</FieldLabel>
        <Textarea
          id={`${id}-body`}
          rows={body.split("\n").length > 5 ? 12 : 5}
          value={body}
          onChange={(e) => setBody(e.target.value)}
          placeholder={t("git.compare.prBodyHint")}
        />
      </Field>
      <div className="flex flex-wrap justify-end gap-2">
        <Hint text={t("gitTalk.draft.about")} focusable={false}>
          <Button type="button" variant="secondary" disabled={cannot} onClick={() => open(true)}>
            {t("gitTalk.draft.open")}
          </Button>
        </Hint>
        <Button type="submit" disabled={cannot}>
          {t("git.compare.open")}
        </Button>
      </div>
    </form>
  );
}
