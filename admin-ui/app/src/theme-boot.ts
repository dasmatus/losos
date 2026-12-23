/* The pre-paint theme stamp.
 *
 * build.ts compiles this file on its own into a standalone IIFE at
 * /theme-boot.js, which each page loads as a blocking classic script in
 * <head>. It runs before the body is parsed, so the palette is already
 * decided by the time anything is painted.
 *
 * It stamps the last signed-in person's colour too (lib/person-accent.ts),
 * so their accent does not arrive a moment after the page, and the
 * television (lib/tv.ts), so a set does not paint the desk and
 * then jump to the 10-foot view.
 *
 * It makes space for the LosOS app's window buttons (lib/app-window.ts), so
 * they do not push the page aside a moment after it is drawn.
 *
 * It starts presentation mode's watch too (lib/presenting.ts), so a page
 * loaded while presenting paints its secrets as bars from the first frame.
 *
 * And it reloads the page once when a start-up script was lost on the way
 * (lib/boot-retry.ts), because nothing in that script can.
 *
 * Keep it importing nothing but lib/theme.ts, lib/person-accent.ts, lib/tv.ts,
 * lib/presenting.ts, lib/app-window.ts and lib/boot-retry.ts, and keep all free of React: whatever this file reaches
 * ends up inlined into that script, and a
 * blocking script in <head> is the one place in the app where every byte is
 * paid for before the user sees anything.
 */
import { applyAppWindow } from "./lib/app-window";
import { retryLostScripts } from "./lib/boot-retry";
import { applyStoredPersonAccent } from "./lib/person-accent";
import { watchPresenting } from "./lib/presenting";
import { applyStoredTheme } from "./lib/theme";
import { applyStoredTvLayout } from "./lib/tv";

retryLostScripts();
applyStoredTheme();
applyStoredPersonAccent();
applyStoredTvLayout();
applyAppWindow();
watchPresenting();
