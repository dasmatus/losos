import * as React from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogBody,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { FieldError } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { emptyDraft, fieldsOf, ruleOf, wordsFit, writtenKinds, type RuleDraft, type WrittenKind } from "@/lib/password-rules/draft";
import { classNames } from "@/lib/password-rules/sentence";
import type { CharacterClass, Rule } from "@/lib/password-rules/types";
import { FieldRow } from "./field-row";
import { Group } from "./rows";

const numberNames: Record<"min" | "times" | "total", MessageKey> = {
  min: "passwordRules.field.min",
  times: "passwordRules.field.times",
  total: "passwordRules.field.total",
};

/** Writing one rule: what the password does, its number or words, and the
 *  administrator's own sentence for it. */
export function PasswordRuleDialog({
  open,
  onAdd,
  onClose,
}: {
  open: boolean;
  onAdd: (rule: Rule) => void;
  onClose: () => void;
}) {
  const t = useT();
  const id = React.useId();
  const [draft, setDraft] = React.useState<RuleDraft>(emptyDraft);
  React.useEffect(() => {
    if (open) setDraft(emptyDraft);
  }, [open]);
  const rule = ruleOf(draft);

  return (
    <Dialog
      open={open}
      onOpenChange={(next) => {
        if (!next) onClose();
      }}
      labelledBy={`${id}-title`}
      describedBy={`${id}-body`}
      dialogClassName="w-[min(34rem,calc(100vw-2rem))]"
    >
      <form
        onSubmit={(event) => {
          event.preventDefault();
          if (rule === null) return;
          onAdd(rule);
          onClose();
        }}
      >
        <DialogHeader>
          <DialogTitle id={`${id}-title`}>{t("passwordRules.new")}</DialogTitle>
          <DialogDescription id={`${id}-body`}>{t("passwordRules.new.hint")}</DialogDescription>
        </DialogHeader>
        <DialogBody>
          <Group>
            <RuleFields id={id} draft={draft} onChange={(part) => setDraft((was) => ({ ...was, ...part }))} />
          </Group>
        </DialogBody>
        <DialogFooter>
          <Button type="button" variant="ghost" onClick={onClose}>
            {t("passwordRules.cancel")}
          </Button>
          <Button type="submit" data-testid="password-rule-add" disabled={rule === null}>
            {t("passwordRules.add")}
          </Button>
        </DialogFooter>
      </form>
    </Dialog>
  );
}

function RuleFields({
  id,
  draft,
  onChange,
}: {
  id: string;
  draft: RuleDraft;
  onChange: (part: Partial<RuleDraft>) => void;
}) {
  const t = useT();
  const { number, most, words } = fieldsOf(draft.kind);
  const text = (field: "words" | "regex" | "label", maxLength: number) => (
    <Input
      id={`${id}-${field}`}
      data-testid={`password-rule-${field}`}
      value={draft[field]}
      maxLength={maxLength}
      autoComplete="off"
      autoCapitalize="none"
      spellCheck={field === "label"}
      onChange={(event) => onChange({ [field]: event.target.value })}
    />
  );
  return (
    <>
      <FieldRow id={`${id}-kind`} title={t("passwordRules.kind")}>
        <NativeSelect
          id={`${id}-kind`}
          data-testid="password-rule-kind"
          className="w-full"
          value={draft.kind}
          onChange={(event) => onChange({ kind: event.target.value as WrittenKind })}
        >
          {writtenKinds.map((kind) => (
            <NativeSelectOption key={kind} value={kind}>
              {t(`passwordRules.kind.${kind}`)}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      </FieldRow>
      {draft.kind === "count" && (
        <FieldRow id={`${id}-of`} title={t("passwordRules.field.of")}>
          <NativeSelect
            id={`${id}-of`}
            className="w-full"
            value={draft.of}
            onChange={(event) => onChange({ of: event.target.value as CharacterClass })}
          >
            {(Object.keys(classNames) as CharacterClass[]).map((of) => (
              <NativeSelectOption key={of} value={of}>
                {t(classNames[of])}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </FieldRow>
      )}
      {words && (
        <FieldRow id={`${id}-words`} title={t("passwordRules.field.words")} hint={t("passwordRules.field.wordsHint")}>
          {text("words", 7000)}
          {!wordsFit(draft) && <FieldError data-testid="password-rule-words-error">{t("passwordRules.field.wordsLimit")}</FieldError>}
        </FieldRow>
      )}
      {number !== null && (
        <FieldRow id={`${id}-number`} title={t(numberNames[number])}>
          <Input
            id={`${id}-number`}
            data-testid="password-rule-number"
            type="number"
            inputMode="numeric"
            min={1}
            max={most}
            value={draft.number}
            onChange={(event) => onChange({ number: event.target.value })}
          />
        </FieldRow>
      )}
      {draft.kind === "pattern" && (
        <FieldRow id={`${id}-regex`} title={t("passwordRules.field.regex")}>
          {text("regex", 200)}
        </FieldRow>
      )}
      <FieldRow id={`${id}-label`} title={t("passwordRules.field.label")} hint={t("passwordRules.field.labelHint")} last>
        {text("label", 160)}
      </FieldRow>
    </>
  );
}
