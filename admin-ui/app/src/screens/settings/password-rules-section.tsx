import * as React from "react";
import { PasswordChecklist, passwordReady } from "@/components/password-checklist";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { HelpLink } from "@/components/ui/help-link";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import { toast } from "@/components/ui/toast";
import { ApiError, isUnauthorized, useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import type { Flaw } from "@/lib/password-rules/language";
import { useFlawMark } from "@/lib/password-rules/use-flaw-mark";
import { postPasswordRules, sharePasswordRules, useDraftRules, usePasswordRules } from "@/lib/password-rules/use-password-rules";
import { FieldRow } from "./field-row";
import { PasswordRuleExamples } from "./password-rule-examples";
import { Group, GroupCaption, PaneSection, Row, RowText, StackRow } from "./rows";

const CodeEditor = React.lazy(() =>
  import("@/components/code-editor").then((editor) => ({ default: editor.CodeEditor })),
);

/* Users › Password rules: the administrator's own rules for new passwords,
 * written in the box's language for them. The text is a draft until it is
 * saved with an example password that keeps every rule: lososd refuses
 * rules no password meets. */
export function PasswordRulesSection({ disabled }: { disabled: boolean }) {
  const t = useT();
  const saved = usePasswordRules();
  const [script, setScript] = React.useState("");
  const [writing, setWriting] = React.useState(false);
  const [examples, setExamples] = React.useState(false);
  // A save answers with the rules it kept, so the draft holds still meanwhile.
  const [busy, setBusy] = React.useState(false);
  const locked = disabled || busy;

  // The box's answer is the new starting point after every save.
  const reset = React.useCallback(() => {
    setScript(saved?.script ?? "");
    setWriting(false);
  }, [saved]);
  React.useEffect(reset, [reset]);
  if (saved === null) return null;

  const add = (rule: string) => setScript((text) => (text.trim() === "" ? rule : `${text.trimEnd()}\n\n${rule}`));
  const shown = writing || script !== "" || !saved.none;
  return (
    <PaneSection data-testid="users-password-rules" title={t("passwordRules.title")} hint={t("passwordRules.hint")}>
      {shown ? (
        <RulesForm
          script={script}
          saved={saved.script}
          disabled={disabled}
          busy={busy}
          onBusy={setBusy}
          onChange={setScript}
          onUndo={reset}
        />
      ) : (
        <Group>
          <Row>
            <RowText title={t("passwordRules.none")} />
          </Row>
        </Group>
      )}
      <div className="flex flex-wrap items-center justify-end gap-2 pt-3">
        <HelpLink entry="password-rules" label={t("passwordRules.help")} className="mr-auto" />
        <Button
          size="sm"
          variant="secondary"
          disabled={locked}
          data-testid="password-rules-examples"
          onClick={() => setExamples(true)}
        >
          {t("passwordRules.examples")}
        </Button>
        {!shown && (
          <Button size="sm" variant="secondary" disabled={locked} data-testid="password-rules-new" onClick={() => setWriting(true)}>
            {t("passwordRules.new")}
          </Button>
        )}
      </div>
      <GroupCaption>{t("passwordRules.hint")}</GroupCaption>
      <PasswordRuleExamples open={examples} script={script} onAdd={add} onClose={() => setExamples(false)} />
    </PaneSection>
  );
}

interface RulesFormProps {
  script: string;
  saved: string;
  disabled: boolean;
  busy: boolean;
  onBusy: (busy: boolean) => void;
  onChange: (script: string) => void;
  onUndo: () => void;
}

function RulesForm({ script, saved, disabled, busy, onBusy, onChange, onUndo }: RulesFormProps) {
  const t = useT();
  const name = useMe()?.name ?? "";
  const id = React.useId();
  const [example, setExample] = React.useState("");
  const [error, setError] = React.useState<string | null>(null);
  const rules = useDraftRules(script);
  const locked = disabled || busy;
  const blank = script.trim() === "";
  const flaw = blank ? null : (rules?.judge(example, name)?.flaw ?? null);
  // Judged on the text on screen, never on the one before the last keystroke.
  const current = blank || rules?.script === script;
  const ready = current && flaw === null && (blank || passwordReady(example, rules, name));
  const mark = useFlawMark(script, flaw);

  const save = async () => {
    if (!ready) return;
    onBusy(true);
    setError(null);
    try {
      const kept = await postPasswordRules(blank ? "" : script, example);
      toast.done(t("passwordRules.saved"), undefined, { keep: true });
      setExample("");
      sharePasswordRules(kept);
    } catch (failure) {
      if (isUnauthorized(failure)) return;
      setError(failure instanceof ApiError && failure.message !== "" ? failure.message : t("passwordRules.failed"));
    } finally {
      onBusy(false);
    }
  };

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        void save();
      }}
    >
      <React.Suspense fallback={<Skeleton className="h-64 w-full rounded-control" />}>
        <CodeEditor
          value={script}
          onChange={onChange}
          language="password-rules"
          label={t("passwordRules.editor")}
          disabled={locked}
          invalid={flaw !== null}
          flaw={mark}
          className="h-64"
        />
      </React.Suspense>
      {flaw !== null && (
        <FieldError className="pt-2" data-testid="password-rules-flaw">
          <FlawText flaw={flaw} />
        </FieldError>
      )}
      {!blank && (
        <Group className="mt-3">
          <FieldRow id={id} title={t("passwordRules.example")} hint={t("passwordRules.exampleHint")}>
            <Input
              id={id}
              data-testid="password-rules-example"
              data-private=""
              value={example}
              autoComplete="off"
              autoCapitalize="none"
              spellCheck={false}
              disabled={locked}
              aria-invalid={error !== null ? true : undefined}
              onChange={(event) => setExample(event.target.value)}
            />
          </FieldRow>
          <StackRow last>
            <PasswordChecklist password={example} rules={rules} name={name} />
          </StackRow>
        </Group>
      )}
      {script !== saved && (
        <div className="flex flex-wrap items-center justify-end gap-2 pt-3">
          {error !== null && (
            <FieldError className="mr-auto" data-testid="password-rules-error">
              {error}
            </FieldError>
          )}
          <Button type="button" size="sm" variant="ghost" disabled={busy} onClick={onUndo}>
            {t("passwordRules.undo")}
          </Button>
          <Button type="submit" size="sm" data-testid="password-rules-save" disabled={locked || !ready}>
            {t("passwordRules.save")}
          </Button>
        </div>
      )}
    </form>
  );
}

function FlawText({ flaw: { line, says } }: { flaw: Flaw }) {
  const t = useT();
  return <>{line === null ? says : t("passwordRules.flaw", { line: String(line), says })}</>;
}
