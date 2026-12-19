import * as React from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { passkeysSupported } from "@/lib/login-factors";
import { useT } from "@/lib/i18n-react";
import { Row, RowText, StackRow } from "./rows";

/* The last row of the factors: a name for a new passkey, then the browser's
 * own dialog makes it. A browser with no WebAuthn says so instead. */

export function NewPasskeyRow({ disabled, onAdd }: { disabled: boolean; onAdd: (label: string) => void }) {
  const t = useT();
  const id = React.useId();
  const [label, setLabel] = React.useState("");
  if (!passkeysSupported()) {
    return (
      <Row last>
        <RowText title={t("ownFactors.passkeyUnsupported")} />
      </Row>
    );
  }
  return (
    <StackRow last>
      <RowText title={t("ownFactors.passkeyNew")} hint={t("ownFactors.passkeyNewHint")} htmlFor={id} />
      <form
        className="flex flex-wrap items-center gap-2"
        onSubmit={(event) => {
          event.preventDefault();
          onAdd(label.trim());
          setLabel("");
        }}
      >
        <Input
          id={id}
          data-testid="own-factors-passkey-label"
          maxLength={64}
          placeholder={t("ownFactors.passkeyLabel")}
          className="w-[16rem] max-sm:w-full"
          value={label}
          disabled={disabled}
          onChange={(event) => setLabel(event.target.value)}
        />
        <Button type="submit" size="sm" variant="secondary" data-testid="own-factors-passkey-add" disabled={disabled}>
          {t("ownFactors.add")}
        </Button>
      </form>
    </StackRow>
  );
}
