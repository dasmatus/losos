/* Step 4: a passkey for this device, offered and never required. The
 * desktop and phone apps sign in with a name and a password, and no passkey
 * helps them. See ./passkey.ts. */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { FingerprintPattern } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { Spinner } from "@/components/ui/spinner";
import { toast } from "@/components/ui/toast";
import { useT } from "@/lib/i18n-react";
import { StepActions, StepHead, StepText, type StepNav } from "./parts";
import { createPasskey, probePasskeySupport, type PasskeySupport } from "./passkey";

type Attempt =
  | { kind: "idle" }
  | { kind: "working" }
  | { kind: "registered" }
  | { kind: "not-implemented" };

export interface StepPasskeyProps extends StepNav {
  boxName: string;
  /** Leaves the step without a passkey. */
  onSkip: () => void;
}

export function StepPasskey({ boxName, onSkip, back, forward }: StepPasskeyProps) {
  const t = useT();
  const [support, setSupport] = React.useState<PasskeySupport | null>(null);
  const [attempt, setAttempt] = React.useState<Attempt>({ kind: "idle" });

  React.useEffect(() => {
    let live = true;
    void probePasskeySupport().then((result) => {
      if (live) setSupport(result);
    });
    return () => {
      live = false;
    };
  }, []);

  const register = async (): Promise<void> => {
    setAttempt({ kind: "working" });
    const outcome = await createPasskey({ label: t("wizard.passkey.label", { name: boxName }) });
    switch (outcome.kind) {
      case "registered":
        setAttempt({ kind: "registered" });
        toast.success(t("wizard.passkey.created.title"), outcome.label, { keep: true });
        return;
      case "cancelled":
        return setAttempt({ kind: "idle" });
      case "not-implemented":
        return setAttempt({ kind: "not-implemented" });
      case "unsupported-here":
        setSupport({ kind: "unavailable", reason: outcome.message });
        return setAttempt({ kind: "idle" });
      case "failed":
        // Back to the button: a second try is one click.
        setAttempt({ kind: "idle" });
        toast.error(t("wizard.passkey.problem.title"), outcome.message, { help: "sign-in-and-spare-key" });
        return;
      default: {
        const unreachable: never = outcome;
        return unreachable;
      }
    }
  };

  const done = (title: string, words: React.ReactNode) => (
    <>
      <StepHead title={title}>{words}</StepHead>
      <div className="wizard-ask">
        <StepActions>
          {back}
          {forward}
        </StepActions>
      </div>
    </>
  );

  if (attempt.kind === "registered") {
    return done(t("wizard.passkey.created.title"), t("wizard.passkey.created.body"));
  }
  // Said plainly, with the way on, never a button that fails.
  if (attempt.kind === "not-implemented") return done(t("wizard.passkey.later"), t("wizard.passkey.notYet.body"));
  if (support?.kind === "unavailable") return done(t("wizard.passkey.later"), support.reason);

  const working = attempt.kind === "working";
  return (
    <>
      <StepHead title={t("wizard.steps.passkey")}>{t("wizard.passkey.body")}</StepHead>
      <div className="wizard-ask">
        {support !== null && !support.platformAuthenticator && <StepText>{t("wizard.passkey.securityKey")}</StepText>}
        <StepActions>
          {back}
          <Button size="lg" variant="outline" onClick={onSkip}>
            {t("wizard.passkey.notNow")}
          </Button>
          <Button size="lg" disabled={support === null || working} onClick={() => void register()}>
            <KeylineIcon icon={FingerprintPattern} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("wizard.passkey.create")}
          </Button>
          {working && <Spinner label={t("wizard.passkey.waiting")} />}
        </StepActions>
      </div>
    </>
  );
}
