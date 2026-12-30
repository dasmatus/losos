/* The guest link over a call: the address the edge made, with the call's
 * guest secret after `#` (guests.ts), and a button that copies it. */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Field, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { useT } from "@/lib/i18n-react";
import { Copy, KeyRound } from "@keyline-icons/react";
import { CallPanel } from "./call-panel";

export interface InvitePanelProps {
  link: string | null;
  onAnother(): void;
  onClose(): void;
}

export function InvitePanel(p: InvitePanelProps) {
  const t = useT();
  const [copied, setCopied] = React.useState(false);
  React.useEffect(() => setCopied(false), [p.link]);

  const copy = (): void => {
    if (p.link === null) return;
    void navigator.clipboard
      .writeText(p.link)
      .then(() => setCopied(true))
      .catch(() => undefined);
  };

  return (
    <CallPanel
      title={t("calls.invite")}
      hint={t("calls.inviteIntro")}
      onClose={p.onClose}
      data-invite-panel=""
    >
      <Field>
        <FieldLabel htmlFor="invite-link">{t("calls.inviteLink")}</FieldLabel>
        <div className="flex gap-2">
          <Input
            id="invite-link"
            readOnly
            spellCheck={false}
            className="font-mono text-[12px]"
            value={p.link ?? t("calls.inviteMaking")}
            data-invite-link={p.link ?? undefined}
            onFocus={(e) => e.currentTarget.select()}
          />
          <Button disabled={p.link === null} onClick={copy}>
            <KeylineIcon icon={Copy} size={16} />
            {copied ? t("calls.inviteCopied") : t("calls.inviteCopy")}
          </Button>
        </div>
      </Field>

      <Alert>
        <KeylineIcon icon={KeyRound} />
        <AlertDescription>{t("calls.inviteSecret")}</AlertDescription>
      </Alert>

      <div className="flex justify-end">
        <Button variant="ghost" disabled={p.link === null} onClick={p.onAnother}>
          {t("calls.inviteAnother")}
        </Button>
      </div>
    </CallPanel>
  );
}
