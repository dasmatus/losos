/* Which screen a presentation goes to. Chromium tells a page about the
 * screens once the person allows it (the Window Management API); Firefox
 * and Safari never do, and there the slides stay where they are. */

export interface ScreenSeen {
  readonly label: string;
  readonly isInternal: boolean;
  readonly isPrimary: boolean;
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
  readonly availLeft: number;
  readonly availTop: number;
  readonly availWidth: number;
  readonly availHeight: number;
  readonly devicePixelRatio: number;
}

export interface Screens {
  readonly screens: readonly ScreenSeen[];
  readonly currentScreen: ScreenSeen;
}

type Asking = Window & { getScreenDetails?: () => Promise<Screens>; screen: Screen & { isExtended?: boolean } };

/** The screens, when there is more than one and the person lets the page
 * see them. The first time, the browser asks. */
export async function seeScreens(view: Window = window): Promise<Screens | null> {
  const { screen, getScreenDetails } = view as Asking;
  if (screen.isExtended !== true || getScreenDetails === undefined) return null;
  try {
    const seen = await getScreenDetails.call(view);
    return seen.screens.length > 1 ? seen : null;
  } catch {
    return null;
  }
}

/** A laptop's own panel. Wayland gives no flag, but the connector's name. */
function builtIn(s: ScreenSeen): boolean {
  return s.isInternal || /\b(eDP|LVDS|DSI)\b/i.test(s.label);
}

function pixels(s: ScreenSeen): number {
  return s.width * s.height * s.devicePixelRatio ** 2;
}

/** The audience's screen: never a laptop's own panel, then the one with
 * the most pixels, then the one that is not the primary. */
export function audienceScreen({ screens }: Screens): ScreenSeen {
  return [...screens].sort(
    (a, b) => Number(builtIn(a)) - Number(builtIn(b)) || pixels(b) - pixels(a) || Number(a.isPrimary) - Number(b.isPrimary),
  )[0]!;
}

/** The speaker's: the primary one, or any other when that has the slides. */
export function speakerScreen({ screens }: Screens, audience: ScreenSeen): ScreenSeen {
  const others = screens.filter((s) => s !== audience);
  return others.find(builtIn) ?? others.find((s) => s.isPrimary) ?? others[0]!;
}

/** Whether the browser may choose a window's screen. Under Wayland only
 * the desktop does, and the page's window then claims to be at 0, 0 even
 * on a screen that is elsewhere. */
export function choosesScreens({ currentScreen: at }: Screens, view: Window = window): boolean {
  if (!/Linux/.test(view.navigator.userAgent) || view.screenX !== 0 || view.screenY !== 0) return true;
  return at.left <= 0 && at.top <= 0 && at.left + at.width > 0 && at.top + at.height > 0;
}

/** Whether the page's window comes to be on `wanted` within a second. */
export async function reaches(seen: Screens, wanted: ScreenSeen): Promise<boolean> {
  for (let tries = 0; tries < 10; tries++) {
    if (seen.currentScreen === wanted) return true;
    await new Promise((done) => setTimeout(done, 100));
  }
  return false;
}
