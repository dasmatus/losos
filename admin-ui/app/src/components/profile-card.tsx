import * as React from "react";
import { PersonAvatar, RoleBadge, type PersonLike } from "@/components/person";
import { cn } from "@/lib/utils";

export interface ProfileLike extends PersonLike {
  pronouns?: string;
  about?: string;
  banner?: string | null | undefined;
}

/** How big each part is on a page of its own, and in miniature on the
 *  card a person's name opens. */
const looks = {
  page: {
    frame: "rounded-card border border-line shadow-card",
    banner: "",
    avatar: "xl",
    lift: "-mt-12 ring-4 ring-surface max-sm:-mt-10 max-sm:size-20",
    name: "text-lg",
  },
  /** The head of a whole page, where a banner of its full height would
   *  push everything else off the screen. */
  wide: {
    frame: "rounded-card border border-line shadow-card",
    banner: "sm:aspect-auto sm:h-52",
    avatar: "xl",
    lift: "-mt-12 ring-4 ring-surface max-sm:-mt-10 max-sm:size-20",
    name: "text-xl",
    /* A phone has no room beside the picture for every button. */
    actions: "max-sm:order-last max-sm:col-span-2 max-sm:justify-start",
  },
  mini: { frame: "", banner: "", avatar: "lg", lift: "-mt-8 ring-4 ring-surface", name: "text-[15px]" },
} as const;

/* A person's card: banner, picture over its lower edge, then name, sign-in
 * name, pronouns and the line about them. The sign-in name is always shown
 * beside the picture, so a picture someone picked can never stand in for
 * who they are. `actions` sit to the right of the picture. */
export function ProfileCard({
  profile,
  actions,
  look = "page",
  handle,
  className,
  ...props
}: {
  profile: ProfileLike;
  actions?: React.ReactNode;
  look?: keyof typeof looks;
  /** What stands for the sign-in name of someone who has none here. */
  handle?: string;
} & Omit<React.ComponentPropsWithoutRef<"div">, "children">) {
  const banner = profile.banner ?? null;
  const [failed, setFailed] = React.useState<string | null>(null);
  const size = looks[look];
  return (
    <div
      data-accent={profile.accent}
      data-slot="profile-card"
      className={cn("overflow-hidden bg-surface", size.frame, className)}
      {...props}
    >
      <div className={cn("relative aspect-[3/1] w-full bg-person-wash", size.banner)} data-slot="profile-banner">
        {banner !== null && failed !== banner && (
          <img
            src={banner}
            alt=""
            draggable={false}
            className="absolute inset-0 size-full object-cover"
            onError={() => setFailed(banner)}
          />
        )}
      </div>
      <div className="px-4 pb-4">
        <div className="grid grid-cols-[auto_minmax(0,1fr)] items-end gap-x-3">
          <PersonAvatar person={profile} size={size.avatar} className={size.lift} />
          {actions !== undefined && (
            <div className={cn("flex flex-wrap justify-end gap-2 pt-3", "actions" in size && size.actions)}>{actions}</div>
          )}
          <div className="col-span-2 mt-2 min-w-0">
            <div className="flex min-w-0 items-center gap-2">
              <p className={cn("truncate leading-snug font-medium text-ink", size.name)} data-testid="profile-card-name">
                {profile.displayName.trim() || profile.name}
              </p>
              {profile.role !== undefined && (profile.role !== "member" || (profile.roleName ?? "") !== "") && (
                <RoleBadge person={profile} className="shrink-0" data-testid="profile-card-role" />
              )}
            </div>
            <p className="truncate text-[13px] leading-snug text-muted" data-testid="profile-card-handle">
              {handle ?? `@${profile.name}`}
              {(profile.pronouns ?? "").length > 0 && ` · ${profile.pronouns}`}
            </p>
            {(profile.about ?? "").length > 0 && (
              <p className="mt-2 text-sm leading-snug text-ink" data-testid="profile-card-about">
                {profile.about}
              </p>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
