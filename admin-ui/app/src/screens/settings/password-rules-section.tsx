import * as React from "react";
import { PasswordChecklist, passwordReady } from "@/components/password-checklist";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { toast } from "@/components/ui/toast";
import { ApiError, isUnauthorized, useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { sentenceOf } from "@/lib/password-rules/sentence";
import type { Rule } from "@/lib/password-rules/types";
import { postPasswordRules, sharePasswordRules, usePasswordRules } from "@/lib/password-rules/use-password-rules";
import { FieldRow } from "./field-row";
import { PasswordRuleDialog } from "./password-rule-dialog";
import { PasswordRulePresets } from "./password-rule-presets";
import { Group, GroupCaption, PaneSection, Row, RowText, StackRow } from "./rows";

/* Users › Password rules: the administrator's own rules for new passwords.
 * Changes are a draft until they are saved together, with an example
 * password that keeps them all: lososd refuses rules no password meets. */
export function PasswordRulesSection({ disabled }: { disabled: boolean }) {
  const t = useT();
  const saved = usePasswordRules();
  const [draft, setDraft] = React.useState<Rule[]>([]);
  const [open, setOpen] = React.useState<"presets" | "rule" | null>(null);
  // A save answers with the rules it kept, so the draft holds still meanwhile.
  const [busy, setBusy] = React.useState(false);
  const locked = disabled || busy;

  // The box's answer is the new starting point after every save.
  React.useEffect(() => setDraft(saved ?? []), [saved]);
  if (saved === null) return null;

  const changed = JSON.stringify(draft) !== JSON.stringify(saved);
  return (
    <PaneSection data-testid="users-password-rules" title={t("passwordRules.title")} hint={t("passwordRules.hint")}>
      <Group>
        {draft.length === 0 && (
          <Row>
            <RowText title={t("passwordRules.none")} />
          </Row>
        )}
        {draft.map((rule, at) => (
          <RuleRow
            key={JSON.stringify([rule, at])}
            rule={rule}
            disabled={locked}
            onRemove={() => setDraft((rules) => rules.filter((_, other) => other !== at))}
          />
        ))}
      </Group>
      <div className="flex flex-wrap justify-end gap-2 pt-3">
        <Button size="sm" variant="secondary" disabled={locked} data-testid="password-rules-presets" onClick={() => setOpen("presets")}>
          {t("passwordRules.presets")}
        </Button>
        <Button size="sm" variant="secondary" disabled={locked} data-testid="password-rules-new" onClick={() => setOpen("rule")}>
          {t("passwordRules.new")}
        </Button>
      </div>
      {changed && <SaveForm draft={draft} disabled={disabled} busy={busy} onBusy={setBusy} onUndo={() => setDraft(saved)} />}
      <GroupCaption>{t("passwordRules.hint")}</GroupCaption>
      <PasswordRulePresets open={open === "presets"} rules={draft} onChange={setDraft} onClose={() => setOpen(null)} />
      <PasswordRuleDialog
        open={open === "rule"}
        onAdd={(rule) => setDraft((rules) => [...rules, rule])}
        onClose={() => setOpen(null)}
      />
    </PaneSection>
  );
}

function RuleRow({ rule, disabled, onRemove }: { rule: Rule; disabled: boolean; onRemove: () => void }) {
  const t = useT();
  const sentence = sentenceOf(t, rule);
  return (
    <Row data-testid="password-rule" data-kind={rule.check.kind}>
      <RowText title={sentence} className="break-words" />
      <Button
        size="sm"
        variant="secondary"
        disabled={disabled}
        aria-label={t("passwordRules.removeNamed", { rule: sentence })}
        onClick={onRemove}
      >
        {t("passwordRules.remove")}
      </Button>
    </Row>
  );
}

interface SaveFormProps {
  draft: Rule[];
  disabled: boolean;
  busy: boolean;
  onBusy: (busy: boolean) => void;
  onUndo: () => void;
}

function SaveForm({ draft, disabled, busy, onBusy, onUndo }: SaveFormProps) {
  const t = useT();
  const me = useMe();
  const id = React.useId();
  const [example, setExample] = React.useState("");
  const [error, setError] = React.useState<string | null>(null);
  const name = me?.name ?? "";
  const ready = draft.length === 0 || passwordReady(example, draft, name);

  const save = async () => {
    if (!ready) return;
    onBusy(true);
    setError(null);
    try {
      const kept = await postPasswordRules(draft, example);
      toast.done(t("passwordRules.saved"), undefined, { keep: true });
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
      className="pt-3"
      onSubmit={(event) => {
        event.preventDefault();
        void save();
      }}
    >
      {draft.length > 0 && (
        <Group>
          <FieldRow id={id} title={t("passwordRules.example")} hint={t("passwordRules.exampleHint")}>
            <Input
              id={id}
              data-testid="password-rules-example"
              data-private=""
              value={example}
              autoComplete="off"
              autoCapitalize="none"
              spellCheck={false}
              disabled={disabled || busy}
              aria-invalid={error !== null ? true : undefined}
              onChange={(event) => setExample(event.target.value)}
            />
          </FieldRow>
          <StackRow last>
            <PasswordChecklist password={example} rules={draft} name={name} />
          </StackRow>
        </Group>
      )}
      <div className="flex flex-wrap items-center justify-end gap-2 pt-3">
        {error !== null && (
          <FieldError className="mr-auto" data-testid="password-rules-error">
            {error}
          </FieldError>
        )}
        <Button type="button" size="sm" variant="ghost" disabled={busy} onClick={onUndo}>
          {t("passwordRules.undo")}
        </Button>
        <Button type="submit" size="sm" data-testid="password-rules-save" disabled={disabled || busy || !ready}>
          {t("passwordRules.save")}
        </Button>
      </div>
    </form>
  );
}
