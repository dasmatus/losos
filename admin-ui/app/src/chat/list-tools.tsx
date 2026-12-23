/* The two buttons at the foot of LosOS Chat's list: desktop notifications,
 * until the browser has been asked, and the message keys. */

import * as React from "react";
import { Bell, Key } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import type { Trust } from "./security";

export function ListTools({ trust, onSecurity }: { trust: Trust; onSecurity: () => void }) {
  const t = useT();
  const [notify, setNotify] = React.useState(typeof Notification !== "undefined" ? Notification.permission : "denied");
  return (
    <>
      {notify === "default" && (
        <Button variant="ghost" size="icon-sm" aria-label={t("chat.notify.ask")} title={t("chat.notify.ask")} onClick={() => void Notification.requestPermission().then(setNotify)}>
          <KeylineIcon icon={Bell} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
      )}
      <Button variant="ghost" size="icon-sm" aria-label={t("chat.security.title")} title={t("chat.security.title")} data-trust={trust} onClick={onSecurity}>
        <KeylineIcon icon={Key} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </Button>
    </>
  );
}
