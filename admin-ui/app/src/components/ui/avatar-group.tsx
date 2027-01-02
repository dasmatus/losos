/* Overlapping faces, each cut out around the one before it, so a group sits
 * on any background without a ring in that background's colour. Adapted from
 * Dice UI's Avatar Group (@diceui in shadcn's registry directory,
 * https://diceui.com/r/avatar-group.json, MIT, Copyright (c) 2024 Sadman
 * Sakib). Changed: LosOS's own avatar sizes in rem, so the cut follows the
 * text size, and a count of the rest in ink. */

import * as React from "react";
import { avatarRem, type AvatarSize } from "@/components/person";
import { cn } from "@/lib/utils";

export interface AvatarGroupProps extends React.ComponentPropsWithoutRef<"span"> {
  /** The size its avatars are drawn in. */
  size?: AvatarSize;
  /** How many circles at most, the count of the rest included. */
  max?: number;
}

export function AvatarGroup({ size = "sm", max = 4, className, children, ...props }: AvatarGroupProps) {
  const faces = React.Children.toArray(children);
  const shown = faces.length > max ? faces.slice(0, max - 1) : faces;
  const rest = faces.length - shown.length;
  return (
    <span data-slot="avatar-group" className={cn("inline-flex shrink-0 items-center", className)} {...props}>
      {shown.map((face, index) => (
        <Place key={React.isValidElement(face) ? face.key : index} size={size} first={index === 0}>
          {face}
        </Place>
      ))}
      {rest > 0 && (
        <Place size={size} first={shown.length === 0} grows>
          <span
            data-slot="avatar-group-count"
            style={{ paddingLeft: `${(avatarRem(size) * 5) / 24}rem`, paddingRight: `${avatarRem(size) / 24}rem` }}
            className={cn(
              "flex h-full flex-1 items-center justify-center rounded-full bg-accent-wash font-medium text-ink tabular-nums select-none",
              size === "2xs" || size === "xs" ? "text-[10px]" : "text-xs",
            )}
          >
            +{rest}
          </span>
        </Place>
      )}
    </span>
  );
}

/** One circle's place, which grows into a pill for a long count. The cut is
 *  lifted while the keyboard is on the face, so its focus ring is whole. */
function Place({ size, first, grows = false, children }: { size: AvatarSize; first: boolean; grows?: boolean; children: React.ReactNode }) {
  const wide = avatarRem(size);
  // Any more, and the cut takes the first of a face's two letters.
  const overlap = wide / 6;
  const gap = wide / 24;
  const cut = `radial-gradient(circle ${wide / 2 + gap}rem at ${overlap - wide / 2}rem 50%, transparent 98%, black 100%)`;
  return (
    <span
      className={cn("inline-flex shrink-0 items-center justify-center", !first && "[mask-image:var(--cut)] focus-within:z-10 focus-within:[mask-image:none]")}
      style={{ [grows ? "minWidth" : "width"]: `${wide}rem`, height: `${wide}rem`, ...(first ? {} : { marginLeft: `${-overlap}rem`, "--cut": cut }) }}
    >
      {children}
    </span>
  );
}
