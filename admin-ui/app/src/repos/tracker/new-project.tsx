import * as React from "react";
import { Link, useNavigate, useSearchParams } from "react-router-dom";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { Textarea } from "@/components/ui/textarea";
import { toast } from "@/components/ui/toast";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useT } from "@/lib/i18n-react";
import { failed, PageTitle } from "../parts";
import { gp } from "../paths";
import { ask } from "../questions";
import { useReadAside } from "../use-read";
import { tracker } from "./api";
import { useTracker } from "./store";

/* Making a project. New board opens it with ?board: a project that needs no
 * repository and opens on its board, with the new issue ready to fill in. */

/** The key the box would pick for a name, shown before it is made
 *  (backend/src/forge/tracker/mod.rs `key_for`). */
export function keyFor(name: string): string {
  const words = name.split(/[^A-Za-z0-9]+|(?<=[a-z])(?=[A-Z])/u).filter((w) => /[A-Za-z]/u.test(w));
  const letters = (s: string) => s.replace(/[^A-Za-z]/gu, "").toUpperCase();
  let key = words.length >= 2 ? words.map((w) => letters(w)[0] ?? "").join("").slice(0, 6) : letters(words[0] ?? "").slice(0, 3);
  if (key.length === 1) key = key + key;
  return key.length >= 2 ? key : "ISS";
}

export function NewProject() {
  const t = useT();
  const board = useSearchParams()[0].get("board") !== null;
  const navigate = useNavigate();
  const { reloadHome } = useTracker();
  const repos = useReadAside(ask.mine());
  const [name, setName] = React.useState("");
  const [key, setKey] = React.useState("");
  const [description, setDescription] = React.useState("");
  const [visibility, setVisibility] = React.useState<"private" | "internal">("private");
  const [repo, setRepo] = React.useState("");
  const [busy, setBusy] = React.useState(false);
  const id = React.useId();
  const shownKey = key !== "" ? key.toUpperCase() : name.trim() !== "" ? keyFor(name) : "";

  const submit = async () => {
    setBusy(true);
    try {
      const p = await tracker.createProject({ name: name.trim(), key: key.trim() || undefined, description, visibility, repo: repo || undefined });
      toast.done(t("tracker.project.made", { name: p.name, key: p.key }));
      // The project's page is drawn from the projects the box lists.
      await reloadHome();
      navigate(gp(board ? `/issues/p/${p.key}?layout=board&new=1` : `/issues/p/${p.key}`));
    } catch (e) {
      failed(t("tracker.error.project"), e);
      setBusy(false);
    }
  };

  return (
    <div className="flex max-w-xl flex-col gap-4">
      <PageTitle>{t(board ? "tracker.board.new" : "tracker.project.new")}</PageTitle>
      {board && (
        <Alert data-prefer-repo>
          <AlertTitle>{t("tracker.board.prefer")}</AlertTitle>
          <AlertDescription>
            <p>{t("tracker.board.preferBody")}</p>
            <Link to={gp("/")} className="font-medium text-accent hover:underline">
              {t("tracker.board.pickRepo")}
            </Link>
          </AlertDescription>
        </Alert>
      )}
      <Card className="p-5">
        <form
          className="flex flex-col gap-4"
          onSubmit={(e) => {
            e.preventDefault();
            void submit();
          }}
          data-new-project
          data-new-board={board ? "" : undefined}
        >
          <Field>
            <FieldLabel htmlFor={`${id}-name`}>{t("tracker.project.name")}</FieldLabel>
            <Input id={`${id}-name`} value={name} onChange={(e) => setName(e.target.value)} autoFocus maxLength={80} />
          </Field>
          <Field>
            <FieldLabel htmlFor={`${id}-key`}>{t("tracker.project.key")}</FieldLabel>
            <Input id={`${id}-key`} value={key} onChange={(e) => setKey(e.target.value.replace(/[^A-Za-z0-9]/gu, "").slice(0, 6))} placeholder={shownKey} className="w-32 font-mono uppercase" />
            <FieldDescription>{t("tracker.project.keyHint", { example: `${shownKey || "LOS"}-12` })}</FieldDescription>
          </Field>
          <Field>
            <FieldLabel htmlFor={`${id}-description`}>{t("tracker.project.description")}</FieldLabel>
            <Textarea id={`${id}-description`} value={description} onChange={(e) => setDescription(e.target.value)} rows={3} />
          </Field>
          <Field>
            <FieldLabel id={`${id}-vis`}>{t("tracker.project.visibility")}</FieldLabel>
            <ToggleGroup variant="outline" value={visibility} onValueChange={(v) => (v === "private" || v === "internal") && setVisibility(v)} aria-labelledby={`${id}-vis`}>
              <ToggleGroupItem value="private">{t("tracker.project.private")}</ToggleGroupItem>
              <ToggleGroupItem value="internal">{t("tracker.project.internal")}</ToggleGroupItem>
            </ToggleGroup>
            <FieldDescription>{t(visibility === "private" ? "tracker.project.privateHint" : "tracker.project.internalHint")}</FieldDescription>
          </Field>
          <Field>
            <FieldLabel htmlFor={`${id}-repo`}>{t("tracker.project.repo")}</FieldLabel>
            <NativeSelect id={`${id}-repo`} value={repo} onChange={(e) => setRepo(e.target.value)}>
              <NativeSelectOption value="">{t("tracker.project.noRepo")}</NativeSelectOption>
              {(repos.data ?? [])
                .filter((r) => r.permissions.admin)
                .map((r) => (
                  <NativeSelectOption key={r.full_name} value={r.full_name}>
                    {r.full_name}
                  </NativeSelectOption>
                ))}
            </NativeSelect>
            <FieldDescription>{t(board ? "tracker.board.newHint" : "tracker.project.repoHint")}</FieldDescription>
          </Field>
          <div className="flex justify-end gap-2">
            <Button type="button" variant="secondary" onClick={() => navigate(-1)}>
              {t("git.cancel")}
            </Button>
            <Button type="submit" disabled={busy || name.trim() === ""}>
              {t(board ? "tracker.board.make" : "tracker.project.make")}
            </Button>
          </div>
        </form>
      </Card>
    </div>
  );
}
