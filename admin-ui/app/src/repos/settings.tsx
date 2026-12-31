import * as React from "react";
import { useNavigate } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { Textarea } from "@/components/ui/textarea";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { AiReviewSetting } from "./ai-review";
import { git, type Repo } from "./api";
import { ChatRoomSetting } from "./chat-room";
import { CollaboratorsSetting } from "./collaborators";
import { DeleteRepoSetting } from "./delete-repo";
import { explain, NotFound, RepoHeader, VisibilityField, WithRepo } from "./parts";
import { gp } from "./paths";
import { PaneFolds } from "@/screens/settings/folds";
import { PaneSection } from "@/screens/settings/rows";

/* A repository's own settings, for the people who administer it: its
 * name, its description, who may see it and work on it, its room in LosOS Chat,
 * whether LosOS Reviewer reviews its pull requests, and deleting it. */

export function SettingsView() {
  return <WithRepo>{(repo, reload) => (repo.permissions.admin ? <Settings repo={repo} reload={reload} /> : <NotFound />)}</WithRepo>;
}

function Settings({ repo, reload }: { repo: Repo; reload: () => void }) {
  const t = useT();
  const id = React.useId();
  const navigate = useNavigate();
  // What is not typed over yet stays as the box last said it.
  const [typed, setTyped] = React.useState<Partial<Pick<Repo, "name" | "description" | "visibility">>>({});
  const { name, description, visibility } = { ...repo, ...typed };
  const [busy, setBusy] = React.useState(false);
  const [error, setError] = React.useState<string | null>(null);
  const changed = name.trim() !== repo.name || description !== repo.description || visibility !== repo.visibility;

  return (
    <div className="flex flex-col gap-4">
      <RepoHeader repo={repo} />
      <PaneFolds className="max-w-xl">
        <PaneSection title={t("git.settings.title")}>
          <form
            className="flex flex-col gap-4 rounded-card border border-line bg-surface p-4"
            data-repo-settings
            onSubmit={(e) => {
              e.preventDefault();
              if (!changed || busy) return;
              setBusy(true);
              git.editRepo(repo.owner.login, repo.name, { name: name.trim(), description, visibility }).then(
                (next) => {
                  setBusy(false);
                  toast.success(t("git.settings.saved"));
                  // A new name is a new route, which loads the repository again;
                  // the same name stays on this route, so it is loaded here.
                  if (next.name === repo.name) reload();
                  else navigate(gp(`/${next.owner.login}/${next.name}/settings`), { replace: true });
                },
                (err: unknown) => {
                  setBusy(false);
                  setError(explain(err));
                },
              );
            }}
          >
            <Field invalid={error !== null}>
              <FieldLabel htmlFor={`${id}-name`}>{t("git.repos.name")}</FieldLabel>
              <Input id={`${id}-name`} value={name} autoComplete="off" spellCheck={false} onChange={(e) => setTyped({ ...typed, name: e.target.value })} />
              {error !== null && <FieldError>{error}</FieldError>}
            </Field>
            <Field>
              <FieldLabel htmlFor={`${id}-description`}>{t("git.repos.description")}</FieldLabel>
              <Textarea id={`${id}-description`} rows={2} value={description} onChange={(e) => setTyped({ ...typed, description: e.target.value })} />
            </Field>
            <VisibilityField value={visibility} onChange={(next) => setTyped({ ...typed, visibility: next })} />
            <div className="flex justify-end">
              <Button type="submit" disabled={!changed || busy}>
                {t("git.settings.save")}
              </Button>
            </div>
          </form>
        </PaneSection>
        <CollaboratorsSetting repo={repo} />
        <ChatRoomSetting repo={repo} reload={reload} />
        <AiReviewSetting owner={repo.owner.login} repo={repo.name} />
        <DeleteRepoSetting repo={repo} />
      </PaneFolds>
    </div>
  );
}
