/* Where a presentation is shown. With a second screen the slides fill it
 * and the speaker's view is on the first; with one, the slides fill that.
 *
 * "alone": one window, the slides.
 * "placed": this window has the slides, the other the speaker's view.
 * "carried": this window has the speaker's view, and the person moves the
 * other, with the slides, to the screen they want. */

import * as React from "react";
import { audienceScreen, choosesScreens, reaches, seeScreens, speakerScreen, type Screens } from "./screens";
import { appSlides, inLososApp } from "@/lib/desktop-app";
import { closeSideWindow, openSideWindow } from "./side-window";

export type Layout = "alone" | "placed" | "carried";

export interface Windows {
  layout: Layout;
  side: Window | null;
  /** Whether the slides fill a screen now. */
  filled: boolean;
  /** Puts the slides in a window of their own. */
  split: () => void;
  /** Fills the screen with the slides, from a press in their window. */
  fill: () => void;
}

interface Titles {
  speaker: string;
  slides: string;
}

export function useWindows(stage: React.RefObject<HTMLElement | null>, titles: Titles, onEnd: () => void): Windows {
  const [shown, setShown] = React.useState<{ layout: Layout; side: Window | null }>({ layout: "alone", side: null });
  const [filled, setFilled] = React.useState(false);
  const live = React.useRef({ on: true, moving: false, layout: "alone" as Layout, side: null as Window | null, titles, onEnd });
  live.current.titles = titles;
  live.current.onEnd = onEnd;

  const show = React.useCallback((layout: Layout, side: Window | null) => {
    Object.assign(live.current, { layout, side });
    setShown({ layout, side });
  }, []);

  /** This window lets the slides go and keeps the speaker's view. */
  const carry = React.useCallback(() => {
    const now = live.current;
    const side = openSideWindow(now.titles.slides, null);
    if (side === null) return false;
    show("carried", side);
    if (document.fullscreenElement !== null) void document.exitFullscreen().catch(() => {});
    return true;
  }, [show]);

  const place = React.useCallback(
    async (seen: Screens) => {
      const now = live.current;
      const audience = audienceScreen(seen);
      now.moving = true;
      await stage.current?.requestFullscreen({ screen: audience } as FullscreenOptions).catch(() => {});
      const there = document.fullscreenElement !== null && (await reaches(seen, audience));
      now.moving = false;
      if (!now.on) return;
      // Without full screen (the browser refused) the slides stay here.
      if (document.fullscreenElement === null) return;
      if (!there) return void carry();
      const side = openSideWindow(now.titles.speaker, speakerScreen(seen, audience));
      if (side === null) return;
      show("placed", side);
      // A browser may leave full screen over the new window: the slides
      // then wait for a press to fill the screen again.
      now.moving = true;
      setTimeout(() => (now.moving = false), 1000);
    },
    [carry, show, stage],
  );

  React.useEffect(() => {
    const now = live.current;
    now.on = true;
    const left = () => closeSideWindow(now.side);
    window.addEventListener("pagehide", left);
    const leave = () => {
      now.on = false;
      window.removeEventListener("pagehide", left);
      closeSideWindow(now.side);
      if (document.fullscreenElement !== null) void document.exitFullscreen().catch(() => {});
    };
    // The LosOS app puts the slides' window on the other screen by itself,
    // and opens none when there is no other.
    if (appSlides() !== null && carry()) return leave;
    void seeScreens().then((seen) => {
      if (!now.on) return;
      if (seen === null) void stage.current?.requestFullscreen?.().catch(() => {});
      else if (choosesScreens(seen)) void place(seen);
      else carry();
    });
    return leave;
  }, [carry, place, stage]);

  // Leaving full screen ends the show, and so does closing the other window.
  React.useEffect(() => {
    const { layout, side } = shown;
    const doc = layout === "carried" && side !== null ? side.document : document;
    let entered = doc.fullscreenElement !== null;
    setFilled(entered);
    const change = () => {
      const full = doc.fullscreenElement !== null;
      setFilled(full);
      if (full) entered = true;
      // This window leaves full screen by itself once the other has the slides.
      else if (entered && !live.current.moving && live.current.on && live.current.layout === layout) live.current.onEnd();
    };
    const closed = () => live.current.on && live.current.onEnd();
    doc.addEventListener("fullscreenchange", change);
    side?.addEventListener("pagehide", closed);
    return () => {
      doc.removeEventListener("fullscreenchange", change);
      side?.removeEventListener("pagehide", closed);
    };
  }, [shown]);

  const fill = React.useCallback(() => {
    const now = live.current;
    const el = now.layout === "carried" ? now.side?.document.documentElement : stage.current;
    void el?.requestFullscreen?.().catch(() => {});
  }, [stage]);

  const split = React.useCallback(() => {
    // A phone's web view would leave the page for the window it cannot open.
    if (live.current.layout === "alone" && (!inLososApp() || appSlides() !== null)) carry();
  }, [carry]);

  // The app's window fills its screen from the start.
  const byApp = shown.layout === "carried" && appSlides() !== null;
  return { ...shown, filled: filled || byApp, split, fill };
}
