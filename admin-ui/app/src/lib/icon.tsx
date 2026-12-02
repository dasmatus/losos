/* Keyline Icons (https://keylineicons.com, MIT). Every icon in the app is a
 * keyline component; this module adds the one `icon`-prop wrapper callers
 * relied on and names the icon-component type. */

import type { ComponentType } from "react";
import type { IconProps } from "@keyline-icons/react";

/** A keyline icon component, e.g. `Check`, `X`, `ArrowRight`. */
export type IconComponent = ComponentType<IconProps>;

export type KeylineIconProps = IconProps & {
  /** The keyline icon component to render. */
  icon: IconComponent;
};

/** Render a keyline icon passed by reference; every other prop is forwarded. */
export function KeylineIcon({ icon: Icon, strokeWidth = 1.5, ...props }: KeylineIconProps) {
  // Keyline marks every svg aria-hidden. A labelled icon has to override that,
  // or the label is never read.
  const labelled = props["aria-label"] != null || props["aria-labelledby"] != null;
  return labelled ? (
    <Icon strokeWidth={strokeWidth} {...props} aria-hidden={false} />
  ) : (
    <Icon strokeWidth={strokeWidth} {...props} />
  );
}
