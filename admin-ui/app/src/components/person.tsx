import * as React from "react";
import { KeylineIcon, type IconComponent } from "@/lib/icon";

import { Badge } from "@/components/ui/badge";
import type { Accent, Role } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Crown, Flag, Shield } from "@keyline-icons/react";

/* A person as every page draws them: their picture, or their initials on
 * their colour (backend/src/profiles.rs). The card with their banner is
 * components/profile-card.tsx.
 *
 * The colour is a `data-accent` attribute that index.css turns into the
 * `--person` and `--person-wash` tokens, never a style, so it holds under
 * the admin page's `style-src 'self'`. A picture that does not load (the
 * spare key's tab, which carries no cookie for an <img>) falls back to the
 * initials without a broken-image icon.
 *
 * A role (backend/src/roles.rs) shows where it helps: a small mark on the
 * avatar's corner for the owner, administrators and moderators when the
 * caller asks for it with `showRole`, and `RoleBadge` beside a name. */

export interface PersonLike {
  name: string;
  displayName: string;
  picture?: string | null | undefined;
  accent?: Accent | null | undefined;
  role?: Role | null | undefined;
  /** The custom role they hold, by its name. */
  roleName?: string | null | undefined;
}

/** The roles that get a mark on the avatar, and its icon. Members and
 *  guests get none: most people are members, and a mark on everyone is a
 *  mark on no one. */
const ROLE_MARKS: Partial<Record<Role, IconComponent>> = {
  owner: Crown,
  admin: Shield,
  moderator: Flag,
};

const SIZES = {
  "2xs": "size-5 text-[9px]",
  xs: "size-6 text-[10px]",
  sm: "size-8 text-xs",
  md: "size-10 text-sm",
  lg: "size-16 text-xl",
  xl: "size-24 text-3xl",
} as const;

export type AvatarSize = keyof typeof SIZES;

/** How wide an avatar of this size is, in rem: the number in its `size-`. */
export function avatarRem(size: AvatarSize): number {
  return Number(/^size-(\d+)/u.exec(SIZES[size])?.[1]) / 4;
}

/** Up to two letters: the first of the first and last words. */
export function initials(displayName: string | undefined, name: string | undefined): string {
  const words = ((displayName ?? "").trim() || (name ?? "")).split(/\s+/u).filter((w) => w.length > 0);
  const first = [...(words[0] ?? "?")][0] ?? "?";
  const last = words.length > 1 ? ([...(words[words.length - 1] ?? "")][0] ?? "") : "";
  return (first + last).toLocaleUpperCase();
}

export function PersonAvatar({
  person,
  size = "md",
  showRole = false,
  className,
  ...props
}: {
  person: PersonLike;
  size?: AvatarSize;
  /** Mark the owner, administrators and moderators on the corner. */
  showRole?: boolean;
} & Omit<React.ComponentPropsWithoutRef<"span">, "children">) {
  const t = useT();
  const picture = person.picture ?? null;
  const [failed, setFailed] = React.useState<string | null>(null);
  const showPicture = picture !== null && failed !== picture;
  const mark = showRole && person.role != null ? ROLE_MARKS[person.role] : undefined;
  const avatar = (
    <span
      data-accent={person.accent}
      data-slot="avatar"
      className={cn(
        "relative inline-flex shrink-0 items-center justify-center overflow-hidden rounded-full",
        "bg-person-wash font-medium text-person select-none",
        SIZES[size],
        className,
      )}
      {...props}
    >
      {showPicture ? (
        <img
          src={picture}
          alt=""
          draggable={false}
          className="size-full object-cover"
          onError={() => setFailed(picture)}
        />
      ) : (
        <span aria-hidden="true">{initials(person.displayName, person.name)}</span>
      )}
    </span>
  );
  if (mark === undefined || person.role == null) return avatar;
  const label = t(`roles.${person.role}`);
  return (
    <span data-slot="avatar-with-role" className="relative inline-flex shrink-0">
      {avatar}
      <span
        data-slot="avatar-role"
        data-role={person.role}
        title={label}
        className={cn(
          "absolute -right-1 -bottom-1 grid place-items-center rounded-full bg-surface text-accent ring-2 ring-surface",
          size === "xs" || size === "sm" ? "size-3.5" : "size-[18px]",
        )}
      >
        <KeylineIcon icon={mark} size={size === "xs" || size === "sm" ? 10 : 12} strokeWidth={2} aria-hidden="true" />
        <span className="sr-only">{label}</span>
      </span>
    </span>
  );
}

/** A person's role as a chip beside their name: the custom role's name
 *  when they hold one. */
export function RoleBadge({
  person,
  className,
  ...props
}: { person: Pick<PersonLike, "role" | "roleName"> } & Omit<
  React.ComponentPropsWithoutRef<"span">,
  "children"
>) {
  const t = useT();
  if (person.role == null) return null;
  const named = (person.roleName ?? "").length > 0 ? person.roleName : null;
  const strong = person.role === "owner" || person.role === "admin" || person.role === "moderator";
  return (
    <Badge
      variant={strong ? "local" : person.role === "guest" ? "outline" : "neutral"}
      data-role={person.role}
      className={className}
      {...props}
    >
      {named ?? t(`roles.${person.role}`)}
    </Badge>
  );
}
