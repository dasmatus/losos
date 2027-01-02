import * as React from "react";
import { HintMark } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { MonoInput } from "@/components/ui/input";
import { useT } from "@/lib/i18n-react";
import { StepActions, StepHead } from "@/screens/wizard/parts";
import { checkSetupCode } from "../session";
import { NextButton } from "./next-button";
import { refusal } from "./problem";

interface StepCodeProps {
  code: string;
  onRight: (code: string) => void;
  onKey: () => void;
}

/** The code on the gateway's screen: whoever can read it may go on. */
export function StepCode({ code, onRight, onKey }: StepCodeProps) {
  const t = useT();
  const id = React.useId();
  const [typed, setTyped] = React.useState(code);
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  const submit = async (event: React.FormEvent): Promise<void> => {
    event.preventDefault();
    setBusy(true);
    try {
      await checkSetupCode(typed);
      onRight(typed);
    } catch (error) {
      setProblem(refusal(error, "gatewaySetup.code.wrong"));
    }
    setBusy(false);
  };

  return (
    <>
      <StepHead title={t("gatewaySetup.code.title")}>{t("gatewaySetup.code.lead")}</StepHead>
      <form onSubmit={(event) => void submit(event)} noValidate className="wizard-ask">
        <Field invalid={problem !== null}>
          <div className="flex items-center gap-1.5">
            <FieldLabel htmlFor={id}>{t("gatewaySetup.code.label")}</FieldLabel>
            <HintMark text={t("gatewaySetup.code.file")} />
          </div>
          <MonoInput
            id={id}
            autoFocus
            autoComplete="off"
            autoCapitalize="characters"
            spellCheck={false}
            maxLength={20}
            className="max-w-[16rem] uppercase"
            value={typed}
            aria-invalid={problem !== null}
            aria-describedby={problem === null ? undefined : `${id}-problem`}
            onChange={(event) => {
              setTyped(event.target.value);
              setProblem(null);
            }}
          />
          <FieldError id={`${id}-problem`}>{problem}</FieldError>
        </Field>
        <StepActions>
          <Button type="button" size="lg" variant="outline" onClick={onKey}>
            {t("admins.signIn.key")}
          </Button>
          <NextButton label={t("wizard.nav.continue")} busy={busy} disabled={typed.trim() === ""} />
        </StepActions>
      </form>
    </>
  );
}
