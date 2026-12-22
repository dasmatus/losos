import { KeylineIcon } from "@/lib/icon";
import { ArrowRight, CircleCheck } from "@keyline-icons/react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { useT } from "@/lib/i18n-react";
import { ReadoutRow, StepActions, type StepNav } from "./parts";

interface PasswordActionsProps extends StepNav {
  /** A password is set already, and this form would set another. */
  again: boolean;
  busy: boolean;
  disabled: boolean;
}

/** The password step's buttons. Setting the first one is the way on; after
 *  that the way on is Continue, and the form sets a different one. */
export function PasswordActions({ back, forward, again, busy, disabled }: PasswordActionsProps) {
  const t = useT();
  return (
    <StepActions>
      {back}
      {busy && <Spinner label={t("wizard.signin.setting")} />}
      <Button type="submit" size="lg" variant={again ? "outline" : "primary"} disabled={disabled}>
        {t(again ? "wizard.signin.setDifferent" : "wizard.signin.set")}
        {!again && <KeylineIcon icon={ArrowRight} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />}
      </Button>
      {again && forward}
    </StepActions>
  );
}

/** What was set, for someone who came Back to this step. */
export function PasswordSet({ account, login }: { account: string; login: string | null }) {
  const t = useT();
  return (
    <Alert variant="ok">
      <KeylineIcon icon={CircleCheck} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <AlertTitle>{t("wizard.signin.done.title")}</AlertTitle>
      <AlertDescription>
        {login !== null && (
          <ReadoutRow label={t("wizard.signin.done.login")} className="mt-2">
            <code className="numeric text-[15px] text-ink select-all">{login}</code>
          </ReadoutRow>
        )}
        <ReadoutRow label={t("wizard.signin.done.name")} className="mt-2">
          <code className="numeric text-[15px] text-ink select-all">{account}</code>
        </ReadoutRow>
      </AlertDescription>
    </Alert>
  );
}
