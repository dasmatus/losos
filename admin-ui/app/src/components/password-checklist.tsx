import { Circle, CircleCheck } from "@keyline-icons/react";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import type { BoxRules } from "@/lib/password-rules/language";
import { cn } from "@/lib/utils";
import { MIN_PASSWORD_CHARS, passwordRules, type PasswordRuleId } from "@/screens/wizard/api";

/* What a new password has to keep, each with a tick that fills in as the
 * person types. On screen before the first keystroke, so a refusal never
 * cites a rule they have not seen: the four every password keeps
 * (backend/people-core/src/password.rs), then the box's own (backend/src/password_rules.rs). */

const baseSentences: Record<PasswordRuleId, MessageKey> = {
  length: "wizard.signin.rule.length",
  cases: "wizard.signin.rule.cases",
  digit: "wizard.signin.rule.digit",
  symbol: "wizard.signin.rule.symbol",
};

interface Line {
  id: string;
  sentence: string;
  met: boolean | null;
}

/** Whether the password can be sent: nothing here says it breaks a rule. */
export function passwordReady(password: string, rules: BoxRules | null, name: string): boolean {
  const own = rules?.judge(password, name)?.rules ?? [];
  return passwordRules(password).every((rule) => rule.met) && own.every((rule) => rule.kept);
}

export function PasswordChecklist({
  password,
  rules = null,
  name = "",
}: {
  password: string;
  /** The box's own rules (`usePasswordRules`). */
  rules?: BoxRules | null;
  /** The sign-in name of the person the password is for. */
  name?: string;
}) {
  const t = useT();
  const answer = rules === null ? { rules: [], flaw: null } : rules.judge(password, name);
  // Rules this page cannot judge are the box's to check.
  const own =
    answer === null || answer.flaw !== null
      ? [{ id: "own", sentence: t("passwordRules.own"), met: null }]
      : answer.rules.map(({ says, kept }, at) => ({ id: `own-${at}`, sentence: says, met: password !== "" && kept }));
  const lines: Line[] = [
    ...passwordRules(password).map(({ id, met }) => ({
      id,
      met,
      sentence: t(baseSentences[id], { count: MIN_PASSWORD_CHARS }),
    })),
    ...own,
  ];
  return (
    <ul
      aria-label={t("wizard.signin.rules")}
      data-testid="password-rules"
      className="flex flex-col gap-1 text-[13px]"
    >
      {lines.map((line) => (
        <ChecklistLine key={line.id} line={line} />
      ))}
    </ul>
  );
}

function ChecklistLine({ line: { id, sentence, met } }: { line: Line }) {
  const t = useT();
  return (
    <li data-rule={id} data-met={String(met)} className={cn("flex items-start gap-1.5", met === true ? "text-ok" : "text-ink")}>
      <KeylineIcon
        icon={met === true ? CircleCheck : Circle}
        size={16}
        strokeWidth={1.5}
        color="currentColor"
        className="mt-px shrink-0"
        aria-hidden="true"
      />
      <span className="min-w-0 break-words">
        {sentence}
        {met === null && ` ${t("passwordRules.onSave")}`}
        {met !== null && (
          <span className="sr-only"> {met ? t("wizard.signin.rule.met") : t("wizard.signin.rule.unmet")}</span>
        )}
      </span>
    </li>
  );
}
