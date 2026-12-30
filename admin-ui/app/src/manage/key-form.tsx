import * as React from "react";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { MonoInput } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Spinner } from "@/components/ui/progress";
import { boxes } from "@/graph/manage/boxes";
import { ApiError, isWellFormedToken, saveToken } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { Group, PaneHeader, StackRow } from "@/screens/settings/rows";

/** The gateway's manage key, which opens the page without a name. */
export function KeyForm() {
  const t = useT();
  const id = React.useId();
  const [key, setKey] = React.useState("");
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  const submit = async (event: React.FormEvent) => {
    event.preventDefault();
    const candidate = key.trim();
    if (!isWellFormedToken(candidate)) {
      setProblem(t("manage.key.shape"));
      return;
    }
    setBusy(true);
    try {
      await boxes({ token: candidate });
      // The button stays busy until the boxes are drawn in this form's place.
      saveToken(candidate);
    } catch (error) {
      if (error instanceof ApiError && error.status === 401) setProblem(t("manage.key.wrong"));
      else if (error instanceof ApiError && error.status === 404) setProblem(t("manage.key.off"));
      else setProblem(t("manage.key.failed", { message: error instanceof Error ? error.message : "" }));
      setBusy(false);
    }
  };

  return (
    <form onSubmit={(event) => void submit(event)} noValidate>
      <PaneHeader title={t("manage.key.title")} summary={t("manage.key.summary")} />
      <Group>
        <StackRow last>
          <Label htmlFor={id} className="mb-1.5 block">{t("manage.key.label")}</Label>
          <div className="flex flex-wrap gap-2">
            <MonoInput
              id={id}
              value={key}
              autoComplete="off"
              spellCheck={false}
              aria-invalid={problem !== null}
              onChange={(event) => {
                setKey(event.target.value);
                setProblem(null);
              }}
              className="min-w-0 flex-1"
            />
            <Button type="submit" disabled={busy || key.trim() === ""}>
              {busy && <Spinner size={14} label={t("manage.key.submit")} />}
              {t("manage.key.submit")}
            </Button>
          </div>
          {problem !== null && (
            <FieldError className="mt-2">{problem}</FieldError>
          )}
        </StackRow>
      </Group>
    </form>
  );
}
