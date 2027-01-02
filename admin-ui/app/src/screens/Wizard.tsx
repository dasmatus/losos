/* The first-run wizard.
 *
 * Five steps, each a page of its own. A box out of the carton has no password
 * at all, and there is no SSH and no shell login, so nothing (not the owner,
 * not a support call) can sign in until the second step sets one.
 *
 *   1  Trust this box      install the self-signed certificate, come back on
 *                          https, because the next step sends a password and
 *                          a passkey needs a secure context
 *   2  One password        the sign-in name and the password (required)
 *   3  Keep the spare key  the spare admin key, shown and printable once
 *   4  Add a passkey       offered, never required
 *   5  Nearly home         signed in to LosOS Login with that password, from
 *                          this page, and the desktop drawn behind it until
 *                          "Let's go" grows it to the whole window
 *
 * The state is in useSetupRun.ts, the look in wizard-page.css. House rules:
 * no inline style attributes, no emoji, no container-runtime names.
 */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { ArrowLeft, ArrowRight } from "@keyline-icons/react";
import { NoTpmNotice, useRunsWithoutTpm } from "@/components/no-tpm-notice";
import { Button } from "@/components/ui/button";
import { LanguagePicker } from "@/components/ui/language-picker";
import { useT } from "@/lib/i18n-react";
import { useTrustedHttps } from "@/offline/trust";
import { cn } from "@/lib/utils";
import { Closing } from "./wizard/Closing";
import { Salmon } from "./wizard/Salmon";
import { StepBody } from "./wizard/StepBody";
import { StepRail } from "./wizard/StepRail";
import { stepIndex, stepTitle } from "./wizard/steps";
import { trustFulfilled } from "./wizard/useActiveSteps";
import { useSetupRun } from "./wizard/useSetupRun";
import { useSetupState } from "./wizard/useSetupState";
import "./wizard/wizard.css";
import "./wizard/wizard-page.css";
import "./wizard/wizard-foot.css";

export interface WizardProps {
  /** Called once, when the owner leaves the last step. The shell decides what
   *  that means. Without it the wizard shows a closing page and stops. */
  onDone?: () => void;
  /** Called with true once the last step has signed the owner in, and with
   *  false if they go Back from it: the shell draws the desktop behind the
   *  wizard while it is true. */
  onPreview?: (shown: boolean) => void;
}

export default function Wizard({ onDone, onPreview }: WizardProps) {
  const t = useT();
  const setup = useSetupState();
  const run = useSetupRun(setup, onDone);
  const { step, answers } = run;

  // The desktop behind the wizard: on the last step, once there is someone
  // signed in to show it to.
  const previewing = step === "finish" && answers.signedIn !== null;
  // Before the paint, so the page never shows with neither of the two.
  React.useLayoutEffect(() => {
    onPreview?.(previewing);
  }, [previewing, onPreview]);

  /* The step's own <section> takes focus on a move: it carries the
   * aria-label, so landing on it announces which step this is. Skipped on
   * the first render, where pulling focus into the middle of the page would
   * skip the rail for anyone reading with a keyboard or a screen reader. */
  const panel = React.useRef<HTMLElement>(null);
  const moved = React.useRef(false);
  React.useEffect(() => {
    if (moved.current) panel.current?.focus({ preventScroll: true });
    moved.current = true;
  }, [step]);

  /* A box installed without a TPM says so once the password is set: the
   * owner has just decided how to guard the box, which is when its weak spot
   * belongs on screen. It stays through the last step. */
  const noTpm = useRunsWithoutTpm(answers.account !== null);
  // Moving on without the certificate is a choice, and over plain http the
  // button says which.
  const untrusted = !trustFulfilled(setup, useTrustedHttps()) && setup.kind === "ready" && step === "trust";

  // With `onDone` the last step stays as it was while the shell grows the
  // desktop and takes the wizard away.
  if (run.finished && onDone === undefined) return <Closing setup={setup} />;

  const back = run.goBack !== null && (
    <Button variant="outline" size="lg" onClick={run.goBack} className="mr-auto">
      <KeylineIcon icon={ArrowLeft} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t("wizard.nav.back")}
    </Button>
  );
  const forward = untrusted ? (
    <Button variant="outline" size="lg" onClick={run.goForward}>
      {window.location.protocol === "http:" ? t("wizard.trust.stay") : t("wizard.nav.continue")}
    </Button>
  ) : (
    <Button
      variant={step === "finish" && answers.signedIn === "plainHttp" ? "outline" : "primary"}
      size="lg"
      onClick={run.goForward}
      disabled={step === "finish" && answers.signedIn === null}
    >
      {step === "finish" ? t("wizard.nav.letsGo") : t("wizard.nav.continue")}
      <KeylineIcon icon={ArrowRight} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </Button>
  );

  return (
    <>
      <div
        data-testid="wizard"
        data-docked={previewing ? "true" : undefined}
        className={cn("wizard-page", previewing && "wizard-dock")}
      >
        <div className="wizard-step">
          <StepRail index={stepIndex(step, run.steps)} titles={run.steps.map(stepTitle)} />
          {noTpm && <NoTpmNotice className="mb-5" />}
          <section key={step} ref={panel} tabIndex={-1} aria-label={stepTitle(step)} className="outline-none">
            <StepBody step={step} setup={setup} {...answers} onSkip={run.goForward} back={back} forward={forward} />
          </section>
        </div>
        {!previewing && (
          <div className="wizard-foot">
            {/* On the very first page: someone who cannot read the browser's
                language has to be able to switch before a step asks them
                anything. */}
            <LanguagePicker className="wizard-language" />
            <Salmon />
          </div>
        )}
      </div>
      <canvas ref={run.canvas} hidden className="wizard-wipe" aria-hidden="true" />
    </>
  );
}
