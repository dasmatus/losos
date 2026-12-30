import * as React from "react";
import { Link } from "react-router-dom";
import { Button } from "@/components/ui/button";
import { FieldError } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import type { LoginRules } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { paneHref } from "@/lib/routes";
import { FieldRow } from "./field-row";
import { Group, GroupCaption, PaneSection, SwitchRow } from "./rows";
import type { PeopleChanges } from "./people-changes";

/* Users › Sign-in rules: LosOS Login's second factor and how long a password
 * lasts. An edge gateway's page keeps them for all its boxes (src/manage/). */

enum Days {
  /** backend/src/login.rs, `MAX_PASSWORD_DAYS`. */
  Most = 1200,
  /** What the days field starts at when the rule is switched on. */
  First = 90,
}

interface SignInRulesProps {
  rules: LoginRules;
  people: PeopleChanges;
  disabled: boolean;
  /** Said instead of the caption, and the rules can be saved as they are. */
  undecided?: string | null;
}

export function SignInRulesSection({ rules, people, disabled, undecided = null }: SignInRulesProps) {
  const t = useT();
  const ids = { twoFactor: React.useId(), expire: React.useId(), days: React.useId() };
  const [twoFactor, setTwoFactor] = React.useState(rules.twoFactor);
  const [expire, setExpire] = React.useState(rules.passwordDays > 0);
  const [days, setDays] = React.useState(String(rules.passwordDays > 0 ? rules.passwordDays : Days.First));
  const [error, setError] = React.useState<{ message: string; ownFactor: boolean } | null>(null);

  // The box's answer is the new starting point after every save.
  React.useEffect(() => {
    setTwoFactor(rules.twoFactor);
    setExpire(rules.passwordDays > 0);
    if (rules.passwordDays > 0) setDays(String(rules.passwordDays));
  }, [rules.twoFactor, rules.passwordDays]);

  const count = Number(days);
  const daysValid = Number.isInteger(count) && count >= 1 && count <= Days.Most;
  const next: LoginRules = { twoFactor, passwordDays: expire ? count : 0 };
  const changed = undecided !== null || next.twoFactor !== rules.twoFactor || next.passwordDays !== rules.passwordDays;
  const ready = changed && (!expire || daysValid);

  const save = async () => {
    if (!ready) return;
    setError(null);
    const outcome = await people.setRules(next);
    if (!outcome.ok && outcome.message.length > 0) {
      const ownFactor = outcome.status === 409;
      setError({ message: ownFactor ? t("users.rules.needsOwnFactor") : outcome.message, ownFactor });
    }
  };

  return (
    <PaneSection data-testid="users-rules" title={t("users.rules.title")}>
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void save();
        }}
      >
        <Group>
          <SwitchRow
            id={ids.twoFactor}
            title={t("users.rules.twoFactor")}
            description={t("users.rules.twoFactorDetail")}
            checked={twoFactor}
            disabled={disabled}
            onCheckedChange={setTwoFactor}
          />
          <SwitchRow
            id={ids.expire}
            title={t("users.rules.expire")}
            description={t("users.rules.expireDetail")}
            checked={expire}
            disabled={disabled}
            last={!expire}
            onCheckedChange={setExpire}
          />
          {expire && (
            <FieldRow
              id={ids.days}
              title={t("users.rules.days")}
              hint={t("users.rules.daysDetail", { max: String(Days.Most) })}
              last
            >
              <Input
                id={ids.days}
                data-testid="users-rules-days"
                type="number"
                inputMode="numeric"
                min={1}
                max={Days.Most}
                value={days}
                disabled={disabled}
                aria-invalid={!daysValid ? true : undefined}
                onChange={(event) => setDays(event.target.value)}
              />
            </FieldRow>
          )}
        </Group>
        <div className="flex flex-wrap items-center justify-end gap-3 pt-3">
          {error !== null && (
            <FieldError className="mr-auto" data-testid="users-rules-error">
              {error.message}{" "}
              {error.ownFactor && (
                <Link to={paneHref("account")} className="underline underline-offset-2">
                  {t("users.rules.openAccount")}
                </Link>
              )}
            </FieldError>
          )}
          <Button type="submit" size="sm" data-testid="users-rules-save" disabled={disabled || !ready}>
            {t("users.rules.save")}
          </Button>
        </div>
      </form>
      <GroupCaption>{undecided ?? t("users.rules.caption")}</GroupCaption>
    </PaneSection>
  );
}
