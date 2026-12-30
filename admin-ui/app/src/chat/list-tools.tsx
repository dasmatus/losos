/* The two entries at the foot of LosOS Chat's list: desktop notifications,
 * until the browser has been asked, and the message keys. */

import * as React from "react";
import { Bell, Key } from "@keyline-icons/react";
import { Glyph } from "@/components/sidebar-glyph";
import { SidebarMenuSubButton, SidebarMenuSubItem } from "@/components/ui/sidebar";
import { useT } from "@/lib/i18n-react";
import type { Trust } from "./security";

export function ListTools({ trust, onSecurity }: { trust: Trust; onSecurity: () => void }) {
  const t = useT();
  const [notify, setNotify] = React.useState(typeof Notification !== "undefined" ? Notification.permission : "denied");
  return (
    <>
      {notify === "default" && (
        <SidebarMenuSubItem>
          <SidebarMenuSubButton onClick={() => void Notification.requestPermission().then(setNotify)}>
            <Glyph icon={Bell} />
            <span className="truncate">{t("chat.notify.ask")}</span>
          </SidebarMenuSubButton>
        </SidebarMenuSubItem>
      )}
      <SidebarMenuSubItem>
        <SidebarMenuSubButton data-trust={trust} onClick={onSecurity}>
          <Glyph icon={Key} />
          <span className="truncate">{t("chat.security.title")}</span>
        </SidebarMenuSubButton>
      </SidebarMenuSubItem>
    </>
  );
}
