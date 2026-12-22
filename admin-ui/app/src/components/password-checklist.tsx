import { Circle, CircleCheck } from "@keyline-icons/react";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { keeps } from "@/lib/password-rules/check";
import { sentenceOf } from "@/lib/password-rules/sentence";
import type { Rule } from "@/lib/password-rules/types";
import { cn } from "@/lib/utils";
import { MIN_PASSWORD_CHARS, passwordRules, type PasswordRuleId } from "@/screens/wizard/api";

/* What a new password has to keep, each with a tick that fills in as the
 * person types. On screen before the first keystroke, so a refusal never
 * cites a rule they have not seen: the four every password keeps
 * (backend/src/setup.rs), then the box's own (backend/src/password_rules.rs). */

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

const seconds = () => Math.floor(Date.now() / 1000);

/** Whether the password can be sent: nothing here says it breaks a rule. */
export function passwordReady(password: string, rules: Rule[] | null, name: string): boolean {
  const setting = { name, now: seconds() };
  return (
    passwordRules(password).every((rule) => rule.met) &&
    (rules ?? []).every((rule) => keeps(rule.check, password, setting) !== false)
  );
}

export function PasswordChecklist({
  password,
  rules = null,
  name = "",
  className,
}: {
  password: string;
  /** The box's own rules (`usePasswordRules`). */
  rules?: Rule[] | null;
  /** The sign-in name of the person the password is for. */
  name?: string;
  className?: string;
}) {
  const t = useT();
  const setting = { name, now: seconds() };
  const lines: Line[] = [
    ...passwordRules(password).map(({ id, met }) => ({
      id,
      met,
      sentence: t(baseSentences[id], { count: MIN_PASSWORD_CHARS }),
    })),
    ...(rules ?? []).map((rule, at) => ({
      id: `own-${at}`,
      met: password !== "" && keeps(rule.check, password, setting),
      sentence: sentenceOf(t, rule),
    })),
  ];
  return (
    <ul
      aria-label={t("wizard.signin.rules")}
      data-testid="password-rules"
      className={cn("flex flex-col gap-1 text-[13px]", className)}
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
