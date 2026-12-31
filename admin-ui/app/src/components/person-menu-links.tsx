import type * as React from "react";
import { Menu } from "@base-ui/react/menu";
import { menuItemClass } from "@/components/preferences-menu";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { CircleUser, IdCard } from "@keyline-icons/react";

export function MenuIcon({ icon }: { icon: IconComponent }) {
  return <KeylineIcon icon={icon} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />;
}

/** The person's own places in the menu under their name: their profile page
 *  and Your account. A link left out has no entry. */
export function PersonMenuLinks({ profile, account }: { profile?: React.ReactElement | undefined; account?: React.ReactElement | undefined }) {
  const t = useT();
  return (
    <>
      {profile !== undefined && (
        <Menu.LinkItem render={profile} className={menuItemClass} data-testid="person-menu-profile">
          <MenuIcon icon={IdCard} />
          <span className="flex-1">{t("profile.page.yours")}</span>
        </Menu.LinkItem>
      )}
      {account !== undefined && (
        <Menu.LinkItem render={account} className={menuItemClass}>
          <MenuIcon icon={CircleUser} />
          <span className="flex-1">{t("settings.panes.account.label")}</span>
        </Menu.LinkItem>
      )}
    </>
  );
}
