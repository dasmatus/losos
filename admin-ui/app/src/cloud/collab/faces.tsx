import type * as React from "react";
import { useT } from "@/lib/i18n-react";
import { PersonAvatar } from "@/components/person";
import { AvatarGroup } from "@/components/ui/avatar-group";
import { PersonPopover } from "@/people/person-popover";
import type { Presence } from "./editor";
import { boxOf, nameOf } from "./people";

/* Who has the file open: each person's picture, or their initials, edged
 * in the colour their cursor has in the text (components/person.tsx). The
 * same person in two tabs is one face. */

/** Someone on this box opens their card; of a visitor from another box
 *  this one knows nothing but the name. */
function FaceOf({ here, user, children }: { here: boolean; user: Presence["user"]; children: React.ReactNode }) {
  if (!here) return <>{children}</>;
  return (
    <PersonPopover who={{ name: nameOf(user.address), displayName: user.name }} label className="flex rounded-full">
      {children}
    </PersonPopover>
  );
}

export function Faces({ people, me }: { people: readonly Presence[]; me: string }) {
  const t = useT();
  const seen = new Map<string, Presence>();
  for (const p of people) if (!seen.has(p.user.address)) seen.set(p.user.address, p);
  // This person first, then the others in the order they arrived.
  const all = [...seen.values()].sort((a, b) => Number(b.user.address === me) - Number(a.user.address === me));
  return (
    <AvatarGroup size="sm" max={6} role="group" aria-label={t("collab.here", { count: all.length })} data-faces>
      {all.map(({ user }) => {
        const you = user.address === me;
        const label = you ? t("collab.you", { name: user.name }) : user.name;
        // A picture is a URL on its person's own box, so only someone on
        // this box shows theirs; the rest show initials on their colour.
        const here = boxOf(user.address) === boxOf(me);
        const picture = here ? (user.picture ?? null) : null;
        return (
          <span key={user.address} className="inline-flex" title={`${label}\n${user.address}`} data-face={user.address}>
            <FaceOf here={here} user={user}>
              <PersonAvatar
                person={{ name: nameOf(user.address), displayName: user.name, accent: user.accent, picture }}
                size="sm"
                className="border-2 border-person"
              />
            </FaceOf>
            <span className="sr-only">{label}</span>
          </span>
        );
      })}
    </AvatarGroup>
  );
}
