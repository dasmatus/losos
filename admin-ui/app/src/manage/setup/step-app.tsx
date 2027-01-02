import * as React from "react";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { ApiError } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { StepActions, StepHead } from "@/screens/wizard/parts";
import { AppPicture } from "../app-picture";
import { giveCode, givePassword, type Ticket } from "../session";
import { NextButton } from "./next-button";
import { refusal } from "./problem";

enum Ticking {
  /** The gateway drops a ticket after ten minutes; a little less here. */
  StaleMs = 590_000,
}

interface StepAppProps {
  name: string;
  password: string;
  begun: Ticket;
  onSession: (token: string) => void;
}

/** The authenticator app, and the first code from it. */
export function StepApp({ name, password, begun, onSession }: StepAppProps) {
  const t = useT();
  const id = React.useId();
  const [ticket, setTicket] = React.useState(begun);
  const since = React.useRef(performance.now());
  const [code, setCode] = React.useState("");
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  const refused = async (error: unknown): Promise<string> => {
    const late = error instanceof ApiError && error.status === 403 && performance.now() - since.current > Ticking.StaleMs;
    if (!late) return refusal(error, "gatewaySetup.app.wrong");
    setTicket(await givePassword(name, password));
    since.current = performance.now();
    return t("gatewaySetup.app.late");
  };
  const submit = async (event: React.FormEvent): Promise<void> => {
    event.preventDefault();
    setBusy(true);
    try {
      onSession((await giveCode(ticket.ticket, code)).token);
    } catch (error) {
      setProblem(await refused(error).catch((again: unknown) => refusal(again, "gatewaySetup.app.wrong")));
      setCode("");
      setBusy(false);
    }
  };

  return (
    <>
      <StepHead title={t("gatewaySetup.app.title")}>{t("gatewaySetup.app.lead")}</StepHead>
      <form onSubmit={(event) => void submit(event)} noValidate className="wizard-ask">
        {ticket.app !== null && <AppPicture app={ticket.app} />}
        <Field invalid={problem !== null}>
          <FieldLabel htmlFor={id}>{t("ownFactors.app.code")}</FieldLabel>
          <Input
            id={id}
            inputMode="numeric"
            autoComplete="one-time-code"
            maxLength={6}
            className="max-w-[10rem]"
            value={code}
            aria-invalid={problem !== null}
            aria-describedby={problem === null ? undefined : `${id}-problem`}
            onChange={(event) => {
              setCode(event.target.value.replace(/\D/g, ""));
              setProblem(null);
            }}
          />
          <FieldError id={`${id}-problem`}>{problem}</FieldError>
        </Field>
        <StepActions>
          <NextButton label={t("wizard.nav.continue")} busy={busy} disabled={!/^\d{6}$/.test(code)} />
        </StepActions>
      </form>
    </>
  );
}
