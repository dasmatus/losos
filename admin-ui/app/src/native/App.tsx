/* The app shell: setting up this computer for the signed-in box, or Connect
 * when there is none.
 * The Liquid Glass level goes to the window, and the native header (the
 * macOS title bar, the window title elsewhere) follows the screen. */

import * as React from "react";

import { useT } from "@/lib/i18n-react";
import { glue, inApp } from "./glue";
import { Note, Stage } from "./kit";
import { useApple, useReduceTransparency } from "./platform";
import { glassLevel, useSettings } from "./settings";
import { Connect } from "./screens/Connect";
import { Setup } from "./screens/Setup";
import { useDesk } from "./use-desk";

export function App() {
  const t = useT();
  const apple = useApple();
  const settings = useSettings();
  const glass = glassLevel(settings, { apple, reduceTransparency: useReduceTransparency() });

  React.useEffect(() => {
    if (inApp()) void glue.setGlass(glass).catch(() => {});
  }, [glass]);

  const view = useDesk();
  const signedIn = view !== null && view.url !== null && view.name !== null;
  const title = t(signedIn ? "native.setup.title" : "native.connect.title");
  React.useEffect(() => {
    document.title = title;
    if (inApp()) void glue.setTitle(title).catch(() => {});
  }, [title]);

  /* After sign-in the window navigates to the box's own web UI, so the
   * native side only ever shows Connect and Set up. */
  const screen = view === null ? null : signedIn ? <Setup view={view} /> : <Connect last={view} />;
  const body = inApp() ? screen : <Note>{t("native.notApp")}</Note>;

  /* The strip the window is dragged by. macOS draws its own title bar over
   * the top of the window (titleBarStyle Overlay); on Windows and Linux the
   * app puts the window's buttons in this row. */
  const bar = (
    <>
      {apple && <div data-tauri-drag-region className="h-7 w-full shrink-0" />}
      <div data-tauri-drag-region className="hidden h-10 w-full shrink-0 [[data-losos-app=page]_&]:block" />
    </>
  );

  return <Stage bar={bar}>{body}</Stage>;
}
