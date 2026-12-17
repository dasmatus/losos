import * as React from "react";
import { Menu } from "@base-ui/react/menu";
import { KeylineIcon } from "@/lib/icon";

import { PersonAvatar } from "@/components/person";
import { PresentingMenuItem } from "@/components/presenting";
import { DisplayMenu, menuItemClass, PreferenceItems } from "@/components/preferences-menu";
import { KbdGroup } from "@/components/ui/kbd";
import { popupMotion } from "@/components/ui/motion";
import { signOut as signOutOfBox, useMe, type Accent } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { isSignOutShortcut, signOutKeys } from "@/lib/shortcuts";
import { applyPersonAccent } from "@/lib/person-accent";
import { useSiteLink } from "@/lib/site";
import { cn } from "@/lib/utils";
import { TourMenuItem } from "@/tour/menu-item";
import { ArrowDown, CircleUser, LogOut } from "@keyline-icons/react";

/* Who this tab is signed in as, and the menu under them: who they are in
 * full, the appearance and the language, Your account, Take the tour, Sign
 * out with its keys. shadcn's Dropdown Menu on Base UI, like the pin menu:
 * its positioner and scroll lock write CSSOM, which the admin CSP allows.
 *
 * It lives at the foot of the sidebar (components/app-sidebar.tsx); someone
 * of another box signed in to LosOS Repos uses the same menu there. `full`
 * draws the footer's full-width card with the name, the second line and the
 * banner blurred behind them; the bar's version is compact and hides the
 * name on a phone. `side` is which way the menu opens: up from the sidebar's
 * foot, down from a bar. Sign out is also Alt+Shift+Q (lib/shortcuts.ts)
 * wherever this menu is drawn, and presentation mode
 * (components/presenting.tsx) Alt+Shift+H on every page. */

export interface PersonMenuPerson {
  /** What the menu shows: the person's name, or "Spare admin key". */
  label: string;
  /** The longer line at the top of the menu, and the trigger's aria-label. */
  tip: string;
  /** The second line under the name in the sidebar's full-width row. */
  subtitle?: string | undefined;
  /** Their picture (PersonAvatar size xs); a person icon without one. */
  avatar?: React.ReactNode;
  /** Your account, as a link element: `<a href="/settings/account" />` or a
   *  router `<Link to="/settings/account" />`. Left out, no such entry. */
  accountLink?: React.ReactElement | undefined;
  /** The colour they picked for themselves, which becomes the page's accent
   *  (lib/person-accent.ts); null when they picked none, which keeps the
   *  box's teal. Left out while the page does not know yet, which keeps
   *  whatever the last page load showed. */
  accent?: Accent | null | undefined;
  /** Their banner (`/api/profiles/<name>/banner?v=N`), drawn blurred behind
   *  the sidebar's card; null or left out, their colour's wash instead. */
  banner?: string | null | undefined;
  /** The colour their name or their pick gives them, for that wash. */
  colour?: Accent | undefined;
}

export function PersonMenu({
  person,
  onSignOut,
  side = "bottom",
  full = false,
  className,
}: {
  person: PersonMenuPerson;
  onSignOut: (() => void) | undefined;
  side?: "bottom" | "top";
  full?: boolean;
  className?: string;
}) {
  const t = useT();
  const accent = person.accent;
  React.useEffect(() => {
    if (accent !== undefined) applyPersonAccent(accent);
  }, [accent]);

  React.useEffect(() => {
    if (onSignOut === undefined) return;
    const onKey = (event: KeyboardEvent) => {
      if (!isSignOutShortcut(event)) return;
      event.preventDefault();
      applyPersonAccent(null);
      onSignOut();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onSignOut]);

  // The next person to sign in on this browser starts from the teal.
  const signOut = React.useMemo(
    () =>
      onSignOut &&
      (() => {
        applyPersonAccent(null);
        onSignOut();
      }),
    [onSignOut],
  );

  return (
    <Menu.Root>
      <Menu.Trigger
        data-testid="signed-in-as"
        aria-label={`${person.label}: ${person.tip}`}
        className={cn(
          "group/person inline-flex h-[34px] min-w-0 shrink items-center gap-1.5 rounded-control px-2 text-sm text-ink",
          "hover:bg-surface data-popup-open:bg-surface",
          "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent",
          full && "w-full",
          // The full row is a card: the whole of it opens the menu, so it has
          // no arrow, and the banner sits blurred behind it (CardBackdrop).
          full &&
            "relative isolate h-auto overflow-hidden rounded-card border border-line/70 px-2 py-2 hover:bg-transparent data-popup-open:bg-transparent group-data-[collapsible=icon]/sidebar:border-0",
          full &&
            "group-data-[collapsible=icon]/sidebar:size-9 group-data-[collapsible=icon]/sidebar:justify-center group-data-[collapsible=icon]/sidebar:px-0",
          className,
        )}
      >
        {full && <CardBackdrop banner={person.banner ?? null} colour={person.colour} />}
        {person.avatar ?? (
          <KeylineIcon icon={CircleUser} size={18} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        )}
        {full ? (
          <span className="flex min-w-0 flex-1 flex-col text-left group-data-[collapsible=icon]/sidebar:hidden">
            <span data-testid="signed-in-name" className="truncate text-[13px] leading-tight font-medium">
              {person.label}
            </span>
            {person.subtitle !== undefined && (
              <span className="truncate text-[11.5px] leading-tight text-muted">{person.subtitle}</span>
            )}
          </span>
        ) : (
          <span data-testid="signed-in-name" className="hidden max-w-[12rem] truncate sm:inline">
            {person.label}
          </span>
        )}
        {!full && (
          <KeylineIcon
            icon={ArrowDown}
            size={14}
            strokeWidth={1.5}
            color="currentColor"
            className={cn(
              "text-faint transition-[rotate] duration-150 ease-snap group-data-popup-open/person:rotate-180 max-sm:hidden",
              side === "top" && "rotate-180 group-data-popup-open/person:rotate-0",
            )}
            aria-hidden="true"
          />
        )}
      </Menu.Trigger>
      <Menu.Portal>
        <Menu.Positioner
          side={side}
          align={full ? "start" : "end"}
          sideOffset={6}
          collisionPadding={8}
          className="isolate z-50 outline-none"
        >
          <Menu.Popup
            data-slot="person-menu"
            className={cn(
              "w-64 max-w-[calc(100vw-2rem)] rounded-card border border-line bg-surface p-1 text-ink shadow-pop outline-none",
              popupMotion,
            )}
          >
            <div className="flex flex-col gap-0.5 px-2 pt-1.5 pb-2">
              <span className="truncate text-[13.5px] font-medium">{person.label}</span>
              <span className="text-[12px] leading-snug text-muted">{person.tip}</span>
            </div>
            <Menu.Separator className="my-1 h-px bg-hair" />
            <PreferenceItems />
            <PresentingMenuItem />
            <Menu.Separator className="my-1 h-px bg-hair" />
            {person.accountLink !== undefined && (
              <Menu.LinkItem render={person.accountLink} className={menuItemClass}>
                <ItemIcon icon={CircleUser} />
                <span className="flex-1">{t("settings.panes.account.label")}</span>
              </Menu.LinkItem>
            )}
            <TourMenuItem className={menuItemClass} />
            {signOut !== undefined && (
              <Menu.Item onClick={signOut} className={menuItemClass} data-testid="sign-out">
                <ItemIcon icon={LogOut} />
                <span className="flex-1">{t("shell.signOut")}</span>
                <KbdGroup keys={signOutKeys()} />
              </Menu.Item>
            )}
          </Menu.Popup>
        </Menu.Positioner>
      </Menu.Portal>
    </Menu.Root>
  );
}

/* The sidebar's footer: the person's row, or the appearance and language
 * menu for a page nobody is signed in to. The row reads GET /api/me, the
 * same answer the bar read before it, so the name, the picture, the accent,
 * Your account and Sign out stay exactly as they were. */
export function ShellPersonMenu({ className }: { className?: string }) {
  const t = useT();
  const me = useMe();
  const link = useSiteLink();

  if (me === null) {
    return (
      <div className={cn("flex", className)}>
        <DisplayMenu />
      </div>
    );
  }

  const name = me.spareKey ? t("shell.me.spareKey") : (me.displayName ?? me.name ?? "");
  const tip = me.spareKey
    ? t("shell.me.spareKeyTip")
    : `${t("shell.me.signedIn", { name: me.name ?? name })} ${t(me.admin ? "shell.me.admin" : "shell.me.limited")}`;
  const person: PersonMenuPerson = {
    label: name,
    tip,
    subtitle: me.spareKey ? undefined : (me.name ?? undefined),
    // Only a colour they picked becomes their accent; the spare key keeps the teal.
    accent: !me.spareKey && me.accentChosen === true ? (me.accent ?? null) : null,
    banner: me.spareKey ? null : (me.banner ?? null),
    colour: me.spareKey ? undefined : me.accent,
  };
  if (!me.spareKey && me.name) {
    person.avatar = (
      <PersonAvatar
        size="xs"
        data-testid="signed-in-avatar"
        person={{ name: me.name, displayName: me.displayName ?? me.name, picture: me.picture, accent: me.accent }}
      />
    );
    person.accountLink = link("/settings/account");
  }

  return (
    <PersonMenu person={person} onSignOut={signOutOfBox} side="top" full className={className} />
  );
}

/* Behind the card: the banner blurred, or their colour's wash when they set
 * none or it fails to load, under the veil. Gone on the narrow rail, where
 * only the picture is left. */
function CardBackdrop({ banner, colour }: { banner: string | null; colour: Accent | undefined }) {
  const [failed, setFailed] = React.useState<string | null>(null);
  return (
    <span
      aria-hidden="true"
      data-slot="person-card-backdrop"
      data-accent={colour}
      className="absolute inset-0 -z-10 bg-person-wash group-data-[collapsible=icon]/sidebar:hidden"
    >
      {banner !== null && failed !== banner && (
        <img
          src={banner}
          alt=""
          draggable={false}
          data-testid="person-card-banner"
          className="absolute inset-0 size-full scale-125 object-cover blur-md"
          onError={() => setFailed(banner)}
        />
      )}
      <span className="absolute inset-0 bg-surface/60 transition-colors duration-150 group-hover/person:bg-surface/45 group-data-popup-open/person:bg-surface/45" />
    </span>
  );
}

function ItemIcon({ icon }: { icon: typeof CircleUser }) {
  return <KeylineIcon icon={icon} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />;
}
