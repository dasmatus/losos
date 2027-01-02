/* The password step's three fields: the sign-in name, the password with the
 * eye that shows it, and the password again. */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";
import { Eye, EyeOff } from "@keyline-icons/react";
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@/components/ui/input-group";
import { useT } from "@/lib/i18n-react";

interface PasswordFieldsProps {
  /** The name is asked for once, at the claim. */
  askName: boolean;
  /** What the name is for; a box's own words when left out, null for none. */
  nameHint?: string | null;
  name: string;
  password: string;
  confirm: string;
  onName: (value: string) => void;
  onPassword: (value: string) => void;
  onConfirm: (value: string) => void;
  disabled: boolean;
  problem: string | null;
  problemId: string;
}

export function PasswordFields(props: PasswordFieldsProps) {
  const t = useT();
  const { askName, disabled, problem, problemId, nameHint = t("wizard.signin.nameHint") } = props;
  const [visible, setVisible] = React.useState(false);
  const id = React.useId();
  // A refused name marks the name field; anything else, the two passwords.
  const nameInvalid = problem !== null && problem === t("wizard.signin.badName");
  const invalid = problem !== null && !nameInvalid;
  const describedBy = problem !== null ? problemId : undefined;
  const type = visible ? "text" : "password";

  return (
    <>
      {askName && (
        <Field invalid={nameInvalid} disabled={disabled}>
          <FieldLabel htmlFor={`${id}-name`}>{t("wizard.signin.name")}</FieldLabel>
          <Input
            id={`${id}-name`}
            name="username"
            autoComplete="username"
            autoCapitalize="none"
            spellCheck={false}
            value={props.name}
            disabled={disabled}
            aria-invalid={nameInvalid}
            aria-describedby={nameInvalid ? describedBy : undefined}
            onChange={(event) => props.onName(event.target.value)}
          />
          {nameHint !== null && <FieldDescription>{nameHint}</FieldDescription>}
        </Field>
      )}
      <div className="wizard-two">
        <Field invalid={invalid} disabled={disabled}>
          <FieldLabel htmlFor={`${id}-password`}>{t("wizard.signin.newPassword")}</FieldLabel>
          <InputGroup>
            <InputGroupInput
              id={`${id}-password`}
              name="new-password"
              type={type}
              data-private=""
              autoComplete="new-password"
              value={props.password}
              disabled={disabled}
              aria-invalid={invalid}
              aria-describedby={invalid ? describedBy : undefined}
              onChange={(event) => props.onPassword(event.target.value)}
            />
            <InputGroupAddon align="inline-end">
              <InputGroupButton
                size="icon-xs"
                aria-pressed={visible}
                aria-label={visible ? t("wizard.signin.hide") : t("wizard.signin.show")}
                onClick={() => setVisible((shown) => !shown)}
              >
                <KeylineIcon icon={visible ? EyeOff : Eye} size={20} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              </InputGroupButton>
            </InputGroupAddon>
          </InputGroup>
        </Field>
        <Field invalid={invalid} disabled={disabled}>
          <FieldLabel htmlFor={`${id}-again`}>{t("wizard.signin.again")}</FieldLabel>
          <Input
            id={`${id}-again`}
            name="confirm-password"
            type={type}
            data-private=""
            autoComplete="new-password"
            value={props.confirm}
            disabled={disabled}
            aria-invalid={invalid}
            onChange={(event) => props.onConfirm(event.target.value)}
          />
        </Field>
      </div>
    </>
  );
}
