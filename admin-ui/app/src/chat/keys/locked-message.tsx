/* A message this device has no key for, with the way to its keys. */

import * as React from "react";
import { Lock } from "@keyline-icons/react";
import { KeylineIcon } from "@/lib/icon";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { OpenKeys } from "./use-chat-keys";

export function LockedMessage() {
  const t = useT();
  const open = React.useContext(OpenKeys);
  return (
    <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-[13.5px] text-ink italic">
      <KeylineIcon icon={Lock} className="size-4" />
      <p>{t("chat.message.undecryptable")}</p>
      <Button variant="secondary" size="xs" className="not-italic" onClick={open}>
        {t("chat.security.title")}
      </Button>
    </div>
  );
}
