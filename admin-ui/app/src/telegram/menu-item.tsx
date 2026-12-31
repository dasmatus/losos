import { Menu } from "@base-ui/react/menu";
import { ArrowLeftRight } from "@keyline-icons/react";

import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { OnBox } from "./on-box";

/** Switch box, in the person's menu of a box opened from Telegram. */
export function SwitchBoxMenuItem({ className }: { className: string }) {
  const t = useT();
  if (!OnBox.here) return null;
  return (
    <Menu.LinkItem href={OnBox.switchBox} className={className} data-testid="switch-box">
      <KeylineIcon icon={ArrowLeftRight} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <span className="flex-1">{t("telegram.switchBox")}</span>
    </Menu.LinkItem>
  );
}
