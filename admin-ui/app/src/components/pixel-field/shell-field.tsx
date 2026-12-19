import * as React from "react";

import { getLookState, getServerLookState, isPixelField, pixelStrength, subscribeLook } from "@/lib/look";
import { PixelField } from "./pixel-field";
import "@/styles/frosted.css";

/* The field behind the shell: while nobody is signed in, under the sign-in
 * dialog, and afterwards for a person whose background is Pixels (Settings
 * › Look), at the strength their veil leaves it. styles/index.css clears the
 * shell's own ground while the field is in it, and styles/frosted.css
 * frosts the shell's panels over it. */
export function ShellPixelField({ signedOut }: { signedOut: boolean }) {
  const look = React.useSyncExternalStore(subscribeLook, getLookState, getServerLookState).look;
  if (signedOut) return <PixelField />;
  if (look === null || !isPixelField(look.background)) return null;
  return <PixelField strength={pixelStrength(look.veil)} />;
}
