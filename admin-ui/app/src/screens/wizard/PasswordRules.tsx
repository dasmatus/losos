import { HintMark } from "@/components/hint";
import { KeylineIcon } from "@/lib/icon";
import { Circle, CircleCheck } from "@keyline-icons/react";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { MIN_PASSWORD_CHARS, passwordRules, type PasswordRuleId } from "./api";

/* The four rules, each with a tick that fills in as the owner types. On
 * screen before the first keystroke, so a refusal never cites a rule the
 * owner has not seen; and only four, so the list is read rather than
 * skipped. The server checks the same four (backend/people-core/src/password.rs). */
const ruleKeys: Record<
  PasswordRuleId,
  | "wizard.signin.rule.length"
  | "wizard.signin.rule.cases"
  | "wizard.signin.rule.digit"
  | "wizard.signin.rule.symbol"
> = {
  length: "wizard.signin.rule.length",
  cases: "wizard.signin.rule.cases",
  digit: "wizard.signin.rule.digit",
  symbol: "wizard.signin.rule.symbol",
};

export function PasswordRules({ password }: { password: string }) {
  const t = useT();
  return (
    <ul
      aria-label={t("wizard.signin.rules")}
      data-testid="password-rules"
      className="wizard-rules"
    >
      {passwordRules(password).map((rule) => (
        <li
          key={rule.id}
          data-rule={rule.id}
          data-met={rule.met ? "true" : "false"}
          className={cn("flex items-center gap-2", rule.met && "font-semibold")}
        >
          <KeylineIcon
            icon={rule.met ? CircleCheck : Circle}
            size={20}
            strokeWidth={1.5}
            color="currentColor"
            aria-hidden="true"
          />
          {t(ruleKeys[rule.id], { count: MIN_PASSWORD_CHARS })}
          <span className="sr-only">
            {rule.met ? t("wizard.signin.rule.met") : t("wizard.signin.rule.unmet")}
          </span>
        </li>
      ))}
      <li>
        <HintMark text={t("wizard.signin.hint")} />
      </li>
    </ul>
  );
}
