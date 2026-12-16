/* Take the tour, in the menu under a person's name (components/
 * person-menu.tsx): the way back to the tour for everyone, and the only one
 * for someone who cannot open the About pane. The menu is on every page of
 * the box, LosOS Cloud's too, and only the admin pages draw the tour, so it
 * marks the tour owed (store.ts) and goes to the overview, where it opens.
 * Not there for someone of another box (LosOS Repos), whom this box does
 * not know. */

import { Menu } from "@base-ui/react/menu";
import { useMe } from "@/lib/api";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { useSiteGo } from "@/lib/site";
import { Route } from "@keyline-icons/react";
import { audienceOf } from "./features";
import { takeTour } from "./store";

export function TourMenuItem({ className }: { className: string }) {
  const t = useT();
  const me = useMe();
  const go = useSiteGo();
  if (me === null) return null;
  const member = audienceOf(me) === "member" ? me.name : null;
  return (
    <Menu.Item
      className={className}
      data-testid="take-tour"
      onClick={() => {
        takeTour(member);
        go("/");
      }}
    >
      <KeylineIcon icon={Route} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <span className="flex-1">{t("tour.menu.take")}</span>
    </Menu.Item>
  );
}
