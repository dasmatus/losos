import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { LogIn } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { Field, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { useT } from "@/lib/i18n-react";
import { StepText } from "./parts";
import type { Credentials } from "./StepDesktop";

/* A tab reloaded on this step has forgotten the password, and a refused one
 * is asked again: the name too when this tab never knew it. */
export function PasswordAgain({
  login,
  refused,
  onSubmit,
}: {
  login: string | null;
  refused: boolean;
  onSubmit: (credentials: Credentials) => void;
}) {
  const t = useT();
  const [name, setName] = React.useState(login ?? "");
  const [password, setPassword] = React.useState("");
  const nameId = React.useId();
  const passwordId = React.useId();
  const errorId = React.useId();
  return (
    <form
      className="flex max-w-md flex-col gap-4"
      onSubmit={(event) => {
        event.preventDefault();
        if (name.trim() === "" || password === "") return;
        onSubmit({ login: name.trim(), password });
      }}
    >
      <StepText>{t(refused ? "wizard.desktop.password.refused" : "wizard.desktop.password.again")}</StepText>
      <FieldGroup>
        {login === null && (
          <Field>
            <FieldLabel htmlFor={nameId}>{t("wizard.desktop.password.name")}</FieldLabel>
            <Input
              id={nameId}
              name="username"
              autoComplete="username"
              value={name}
              onChange={(event) => setName(event.target.value)}
            />
          </Field>
        )}
        <Field data-invalid={refused ? "true" : undefined}>
          <FieldLabel htmlFor={passwordId}>{t("wizard.desktop.password.label")}</FieldLabel>
          <Input
            id={passwordId}
            name="current-password"
            type="password"
            autoComplete="current-password"
            autoFocus
            aria-invalid={refused}
            aria-describedby={refused ? errorId : undefined}
            value={password}
            onChange={(event) => setPassword(event.target.value)}
          />
          {refused && <FieldError id={errorId}>{t("wizard.desktop.password.wrong")}</FieldError>}
        </Field>
      </FieldGroup>
      <div>
        <Button type="submit" size="lg" disabled={name.trim() === "" || password === ""}>
          <KeylineIcon icon={LogIn} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {t("wizard.desktop.password.submit")}
        </Button>
      </div>
    </form>
  );
}
