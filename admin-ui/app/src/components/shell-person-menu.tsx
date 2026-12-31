import type * as React from "react";
import { PersonAvatar } from "@/components/person";
import { PersonMenu, type PersonMenuPerson } from "@/components/person-menu";
import { DisplayMenu } from "@/components/preferences-menu";
import { signOut as signOutOfBox, useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { useSiteLink } from "@/lib/site";
import { cn } from "@/lib/utils";

/* The sidebar's footer: the person's row, or the appearance and language
 * menu for a page nobody is signed in to. The row reads GET /api/me, the
 * same answer the bar read before it, so the name, the picture, the accent,
 * their profile, Your account and Sign out stay exactly as they were. `mark`
 * follows the name: the sidebar's sync check (offline/sync-status.tsx). */
export function ShellPersonMenu({ className, mark }: { className?: string; mark?: React.ReactNode }) {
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
    mark,
    // Only a colour they picked becomes their accent; the spare key keeps the teal.
    accent: !me.spareKey && me.accentChosen === true ? (me.accent ?? null) : null,
    banner: me.spareKey ? null : (me.banner ?? null),
    colour: me.spareKey ? undefined : (me.accent ?? undefined),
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
    // Someone a sign-in rule holds can open Your account alone.
    if ((me.locked?.length ?? 0) === 0) person.profileLink = link(`/people/${encodeURIComponent(me.name)}`);
  }

  return (
    <PersonMenu person={person} onSignOut={signOutOfBox} side="top" full className={className} />
  );
}
