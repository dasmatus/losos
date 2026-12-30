import { KeylineIcon } from "@/lib/icon";
import { Info, LogIn } from "@keyline-icons/react";
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { buttonVariants } from "@/components/ui/button";
import { signInUrl } from "@/lib/api";
import { Rich, useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import type { DesktopSignIn } from "./StepDesktop";
import { StepActions, StepHead, StepText, type StepNav } from "./parts";

const spareReason = {
  plainHttp: "wizard.desktop.spare.plainHttp",
  noLogin: "wizard.desktop.spare.noLogin",
  address: "wizard.desktop.spare.address",
} as const;

/* The card over the desktop: who this tab is signed in as. On plain http,
 * where LosOS Login signs nobody in, its first button goes to the encrypted
 * page to do that, and "Let's go" stays here with the spare key. */
export function DesktopHome({ login, how, back, forward }: StepNav & { login: string | null; how: DesktopSignIn }) {
  const t = useT();
  return (
    <>
      <StepHead title={t("wizard.desktop.home")} />
      <div className="wizard-ask">
        {how === "person" ? (
          <StepText data-testid="desktop-ready">
            {login === null ? (
              t("wizard.desktop.ready")
            ) : (
              <Rich k="wizard.desktop.readyNamed" vars={{ name: <strong>{login}</strong> }} />
            )}
          </StepText>
        ) : (
          <Alert variant="default" data-testid="desktop-spare-key">
            <KeylineIcon icon={Info} size={19} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            <AlertTitle>{t("wizard.desktop.spare.title")}</AlertTitle>
            <AlertDescription>
              <p>{t(spareReason[how])}</p>
            </AlertDescription>
          </Alert>
        )}
        <StepActions>
          {back}
          {forward}
          {how === "plainHttp" && (
            <a href={signInUrl()} className={cn(buttonVariants({ size: "lg" }))}>
              <KeylineIcon icon={LogIn} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              {t("wizard.desktop.password.submit")}
            </a>
          )}
        </StepActions>
      </div>
    </>
  );
}
