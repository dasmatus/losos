/* The manage key, put where a password manager takes it: a form with a name
 * and a new password, sent and gone once the gateway has taken the key. That
 * is when a browser offers to save. The key goes in the way typing does,
 * because Firefox and the extensions ignore a value a script assigned. The
 * field keeps the focus: Bitwarden made its offer for the administrator, and
 * takes up this page again only once a field in it has the focus. */

import * as React from "react";
import { flushSync } from "react-dom";
import { KeylineIcon } from "@/lib/icon";
import { Copy, Eye, EyeOff, Printer } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { Field, FieldError, FieldLabel } from "@/components/ui/field";
import { MonoInput } from "@/components/ui/input";
import { toast } from "@/components/ui/toast";
import { boxes } from "@/graph/manage/boxes";
import { useT } from "@/lib/i18n-react";
import { copyText } from "@/screens/wizard/copy";
import { KeySheet } from "@/screens/wizard/KeySheet";
import { StepActions, StepHead } from "@/screens/wizard/parts";
import { ManageKey } from "../manage-key";
import { NextButton } from "./next-button";
import { refusal } from "./problem";

function typeInto(field: HTMLInputElement, value: string): void {
  if (field.value !== "") return;
  field.focus({ preventScroll: true });
  if (!document.execCommand("insertText", false, value)) field.value = value;
}

export function StepKey({ value, onKept }: { value: string; onKept: () => void }) {
  const t = useT();
  const id = React.useId();
  const field = React.useRef<HTMLInputElement>(null);
  const [visible, setVisible] = React.useState(false);
  const [problem, setProblem] = React.useState<string | null>(null);
  const [busy, setBusy] = React.useState(false);

  React.useEffect(() => {
    if (field.current !== null) typeInto(field.current, value);
  }, [value]);

  const copy = async (): Promise<void> => {
    // A browser copies nothing out of a field it hides.
    flushSync(() => setVisible(true));
    if (await copyText(value, field.current)) toast.success(t("gatewaySetup.key.copied"), t("gatewaySetup.key.copiedBody"));
    else toast.error(t("wizard.copyFailedTitle"), t("wizard.signin.key.copyFailed"));
  };
  const submit = async (event: React.FormEvent): Promise<void> => {
    event.preventDefault();
    setBusy(true);
    try {
      await boxes({ token: value });
      onKept();
    } catch (error) {
      setProblem(refusal(error, "manage.key.wrong"));
      setBusy(false);
    }
  };

  return (
    <>
      <StepHead title={t("gatewaySetup.key.title")}>{t("gatewaySetup.key.lead")}</StepHead>
      <form onSubmit={(event) => void submit(event)} noValidate className="wizard-ask">
        <Field>
          <FieldLabel htmlFor={`${id}-name`}>{t("gatewaySetup.key.name")}</FieldLabel>
          <MonoInput id={`${id}-name`} name="username" autoComplete="username" autoCapitalize="none" defaultValue={ManageKey.Name} className="max-w-[16rem]" />
        </Field>
        <Field invalid={problem !== null}>
          <FieldLabel htmlFor={`${id}-key`}>{t("manage.key.label")}</FieldLabel>
          <MonoInput
            ref={field}
            id={`${id}-key`}
            name="new-password"
            type={visible ? "text" : "password"}
            data-private=""
            autoComplete="new-password"
            aria-invalid={problem !== null}
            aria-describedby={problem === null ? undefined : `${id}-problem`}
          />
          <FieldError id={`${id}-problem`}>{problem}</FieldError>
        </Field>
        <StepActions>
          <Button type="button" size="lg" variant="outline" aria-pressed={visible} onClick={() => setVisible((shown) => !shown)}>
            <KeylineIcon icon={visible ? EyeOff : Eye} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t(visible ? "gatewaySetup.key.hide" : "gatewaySetup.key.show")}
          </Button>
          <Button type="button" size="lg" variant="outline" onClick={() => void copy()}>
            <KeylineIcon icon={Copy} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("wizard.signin.key.copy")}
          </Button>
          <Button type="button" size="lg" variant="outline" onClick={() => window.print()}>
            <KeylineIcon icon={Printer} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("wizard.signin.key.print")}
          </Button>
          <NextButton label={t("gatewaySetup.key.save")} busy={busy} />
        </StepActions>
      </form>
      <KeySheet
        title={t("gatewaySetup.key.sheetTitle", { name: window.location.hostname })}
        body={t("gatewaySetup.key.sheetBody", { url: `${window.location.origin}/manage/` })}
        label={t("gatewaySetup.key.sheetKey")}
        value={value}
      />
    </>
  );
}
