/* The editor of one Compose file. The box checks every change the way the
 * start would, so what it refuses is on the page before anything is saved. */

import * as React from "react";
import { useNavigate } from "react-router-dom";
import { Hint } from "@/components/hint";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { FieldError, Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { getDeployed, Pace, refreshDeployed } from "@/lib/deployed";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { useDeployed } from "@/lib/use-deployed";
import { Alert as AlertIcon } from "@keyline-icons/react";
import { ComposeFiles } from "./files";
import { ResetDialog } from "./reset-dialog";
import { releaseOf, resetCompose, saveCompose, type ComposeSource, type ComposeTarget, type ComposeText } from "./target";
import { useCheck } from "./use-check";

const said = (error: unknown): string => (error instanceof Error ? error.message : "");

export function ComposeEditor({ target, source }: { target: ComposeTarget; source: ComposeSource }) {
  const t = useT();
  const navigate = useNavigate();
  const isNew = target.id === null;
  const [name, setName] = React.useState(source.name);
  const [text, setText] = React.useState<ComposeText>({ compose: source.compose, files: source.files });
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);
  const [resetting, setResetting] = React.useState(false);
  const nameId = React.useId();
  const problemId = React.useId();
  const release = target.id ?? releaseOf(name);
  const verdict = useCheck(target, text, release);
  const refused = verdict?.problem ?? null;
  const { worked } = source;

  // What was wrong with the last try is not said of a changed one.
  const rename = (next: string): void => {
    setName(next);
    setProblem(null);
  };
  const write = (next: ComposeText): void => {
    setText(next);
    setProblem(null);
  };
  const done = (message: string): void => {
    toast.success(message);
    void refreshDeployed();
    navigate("/apps");
  };
  const save = async (): Promise<void> => {
    if (isNew && release === "") return setProblem(t("compose.needName"));
    if (text.compose.trim() === "") return setProblem(t("compose.needText"));
    if (isNew && getDeployed().rows?.some((row) => row.kind === "app" && row.id === release) === true) {
      return setProblem(t("compose.nameTaken", { name: release }));
    }
    setProblem(null);
    setBusy(true);
    try {
      await saveCompose(target, text, { release, title: name.trim(), revision: source.revision });
      done(t(isNew ? "compose.added" : "compose.saved", { name: name.trim() }));
    } catch (error) {
      setProblem(said(error) || t("compose.notSaved"));
    } finally {
      setBusy(false);
    }
  };
  const reset = async (): Promise<void> => {
    if (target.id === null) return;
    try {
      await resetCompose(target.id);
      done(t("compose.reset.done", { name: source.name }));
    } catch (error) {
      setResetting(false);
      setProblem(said(error) || t("compose.notSaved"));
    }
  };

  return (
    <div className="flex flex-col gap-4" data-testid="compose-editor">
      {!isNew && <NotWorking target={target} />}
      {target.kind === "app" && (
        <Label htmlFor={nameId} className="flex max-w-sm flex-col gap-1.5">
          <span>{t("compose.name")}</span>
          <Input id={nameId} value={name} maxLength={80} disabled={busy} onChange={(event) => rename(event.target.value)} />
        </Label>
      )}
      <ComposeFiles text={text} onChange={write} disabled={busy} invalid={refused !== null} />
      {refused !== null && (
        <Alert variant="warn" role="status" data-testid="compose-refused">
          <KeylineIcon icon={AlertIcon} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          <AlertTitle>{t("compose.refused")}</AlertTitle>
          <AlertDescription>{refused}</AlertDescription>
        </Alert>
      )}
      <div className="flex flex-wrap items-center gap-2">
        <Button disabled={busy || refused !== null} aria-describedby={problemId} onClick={() => void save()} data-testid="compose-save">
          {busy && <Spinner size={14} label={t("compose.saving")} />}
          {t(isNew ? "compose.add" : "compose.save")}
        </Button>
        {worked !== null && (
          <Hint text={t("compose.workedHint")}>
            <Button variant="secondary" disabled={busy} onClick={() => write(worked)}>
              {t("compose.worked")}
            </Button>
          </Hint>
        )}
        {target.kind === "service" && source.own && (
          <Button variant="secondary" disabled={busy} onClick={() => setResetting(true)}>
            {t("compose.reset")}
          </Button>
        )}
        <Button variant="ghost" disabled={busy} onClick={() => navigate("/apps")}>
          {t("compose.cancel")}
        </Button>
      </div>
      <FieldError id={problemId}>{problem}</FieldError>
      <ResetDialog name={source.name} open={resetting} onClose={() => setResetting(false)} onReset={reset} />
    </div>
  );
}

/** Why it does not run, or why the version before still does, in the box's words. */
function NotWorking({ target }: { target: ComposeTarget }) {
  const t = useT();
  const { rows } = useDeployed(Pace.Page);
  const row = rows?.find((entry) => entry.kind === target.kind && entry.id === target.id);
  if (row === undefined || row.message === null || !["failed", "running"].includes(row.state)) return null;
  return (
    <Alert variant="crit" role="status" data-testid="compose-failed">
      <KeylineIcon icon={AlertIcon} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertTitle>{t(row.state === "failed" ? "compose.failed" : "compose.wentBack", { name: row.name })}</AlertTitle>
      <AlertDescription>{row.message}</AlertDescription>
    </Alert>
  );
}
