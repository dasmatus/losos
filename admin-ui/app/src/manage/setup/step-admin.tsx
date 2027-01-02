import * as React from "react";
import { FieldError, FieldGroup } from "@/components/ui/field";
import { useT } from "@/lib/i18n-react";
import { passwordProblem } from "@/screens/wizard/api";
import { signInName } from "@/screens/wizard/claim";
import { StepActions, StepHead } from "@/screens/wizard/parts";
import { PasswordFields } from "@/screens/wizard/PasswordFields";
import { PasswordRules } from "@/screens/wizard/PasswordRules";
import { makeFirstAdmin, type FirstAdmin } from "../session";
import { BackButton, NextButton } from "./next-button";
import { refusal } from "./problem";

interface StepAdminProps {
  code: string;
  onBack: () => void;
  onMade: (name: string, password: string, first: FirstAdmin) => void;
}

/** The first administrator: a name and a password. */
export function StepAdmin({ code, onBack, onMade }: StepAdminProps) {
  const t = useT();
  const problemId = React.useId();
  const [name, setName] = React.useState("");
  const [password, setPassword] = React.useState("");
  const [again, setAgain] = React.useState("");
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  // The gateway checks the same rules; here the answer comes at once.
  const wrong = (): string | null => {
    if (!signInName.test(name.trim())) return t("wizard.signin.badName");
    return passwordProblem(password) ?? (password === again ? null : t("wizard.signin.mismatch"));
  };
  const submit = async (event: React.FormEvent): Promise<void> => {
    event.preventDefault();
    const local = wrong();
    setProblem(local);
    if (local !== null) return;
    setBusy(true);
    try {
      onMade(name.trim(), password, await makeFirstAdmin(code, name.trim(), password));
    } catch (error) {
      setProblem(refusal(error, "gatewaySetup.code.wrong"));
      setBusy(false);
    }
  };
  const edit = (set: (value: string) => void) => (value: string) => {
    set(value);
    setProblem(null);
  };

  return (
    <>
      <StepHead title={t("gatewaySetup.admin.title")}>{t("gatewaySetup.admin.lead")}</StepHead>
      <form onSubmit={(event) => void submit(event)} noValidate className="wizard-ask">
        <FieldGroup>
          <PasswordFields
            askName
            nameHint={null}
            name={name}
            password={password}
            confirm={again}
            onName={edit((value) => setName(value.toLowerCase()))}
            onPassword={edit(setPassword)}
            onConfirm={edit(setAgain)}
            disabled={busy}
            problem={problem}
            problemId={problemId}
          />
          <PasswordRules password={password} />
          <FieldError id={problemId}>{problem}</FieldError>
        </FieldGroup>
        <StepActions>
          <BackButton onClick={onBack} />
          <NextButton label={t("wizard.nav.continue")} busy={busy} disabled={name.trim() === "" || password === "" || again === ""} />
        </StepActions>
      </form>
    </>
  );
}
