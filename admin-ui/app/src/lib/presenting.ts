/* Presentation mode: while the screen may be seen by others, everything
 * marked `data-private` (styles/presenting.css) is painted as a striped bar.
 *
 * It turns on from three sources, kept apart so that turning one off does
 * not undo another:
 *   manual   the person's own switch, or Alt+Shift+H (Option+Shift+H);
 *            kept in localStorage so every tab and the next load follow it.
 *   capture  a LosOS page of this box is sharing the screen (a call's
 *            screen share): `holdCapture` beats on a BroadcastChannel, and
 *            every page of the box hears it.
 *   system   the LosOS app saw the system record or mirror the screen
 *            (src-tauri/src/capture.rs) and sent a `losos:os-capture` event.
 *
 * A web page cannot tell that another program records it, so on a plain
 * browser only the first two exist. src/theme-boot.ts starts the watch
 * before the first paint, so a reload while presenting never flashes a
 * secret. This file stays free of React for that reason. */

export type PresentingSource = "manual" | "capture" | "system";

enum Name {
  Stored = "losos-presenting",
  Channel = "losos-capture",
  Changed = "losos:presenting",
  System = "losos:os-capture",
}

enum Beat {
  /** How often a page that captures says so. */
  Every = 1500,
  /** How long a page goes on trusting the last beat it heard. */
  Trusted = 4500,
}

/* /theme-boot.js and each page's bundle carry their own copy of this
 * file, so the state lives on the window, where both copies find it. */
interface Shared {
  system: boolean;
  heardCapture: number;
  watching: boolean;
}

class Presenting {
  static get shared(): Shared {
    const host = globalThis as { __LOSOS_PRESENTING__?: Shared };
    host.__LOSOS_PRESENTING__ ??= { system: false, heardCapture: 0, watching: false };
    return host.__LOSOS_PRESENTING__;
  }

  static manual(): boolean {
    try {
      return globalThis.localStorage?.getItem(Name.Stored) === "on";
    } catch {
      return false;
    }
  }

  static sources(): PresentingSource[] {
    const out: PresentingSource[] = [];
    if (Presenting.manual()) out.push("manual");
    if (Date.now() - Presenting.shared.heardCapture < Beat.Trusted) out.push("capture");
    if (Presenting.shared.system) out.push("system");
    return out;
  }

  /** Stamp <html data-presenting="manual capture …"> and tell listeners. */
  static apply(): void {
    if (typeof document === "undefined") return;
    const root = document.documentElement;
    const next = Presenting.sources().join(" ");
    if ((root.dataset["presenting"] ?? "") === next) return;
    if (next === "") delete root.dataset["presenting"];
    else root.dataset["presenting"] = next;
    globalThis.dispatchEvent?.(new Event(Name.Changed));
  }

  static onKey(event: KeyboardEvent): void {
    if (!isPresentingShortcut(event)) return;
    event.preventDefault();
    setManualPresenting(!Presenting.manual());
  }

  static onSystem(event: Event): void {
    Presenting.shared.system = (event as CustomEvent<unknown>).detail === true;
    Presenting.apply();
  }

  static openChannel(): BroadcastChannel | null {
    if (typeof BroadcastChannel === "undefined") return null;
    return new BroadcastChannel(Name.Channel);
  }
}

export function isPresenting(): boolean {
  return Presenting.sources().length > 0;
}

export function presentingSources(): PresentingSource[] {
  return Presenting.sources();
}

/** The event `window` fires whenever the sources change. */
export function presentingEvent(): string {
  return Name.Changed;
}

export function setManualPresenting(on: boolean): void {
  try {
    if (on) globalThis.localStorage?.setItem(Name.Stored, "on");
    else globalThis.localStorage?.removeItem(Name.Stored);
  } catch {
    // Storage refused (a private window's quota): the switch lasts this page.
  }
  Presenting.apply();
}

/** Alt+Shift+H, matched on the physical key like Sign out's Alt+Shift+Q,
 *  because Option+Shift+H types "Ó" on a Mac. */
export function isPresentingShortcut(event: KeyboardEvent): boolean {
  return event.altKey && event.shiftKey && !event.ctrlKey && !event.metaKey && event.code === "KeyH";
}

export function presentingKeys(mac: boolean): readonly string[] {
  return mac ? ["⌥", "⇧", "H"] : ["Alt", "Shift", "H"];
}

/** Start following every source. Safe to call more than once. */
export function watchPresenting(): void {
  if (Presenting.shared.watching || typeof window === "undefined") return;
  Presenting.shared.watching = true;
  window.addEventListener("keydown", Presenting.onKey, true);
  window.addEventListener("storage", (event) => event.key === Name.Stored && Presenting.apply());
  window.addEventListener(Name.System, Presenting.onSystem);
  Presenting.openChannel()?.addEventListener("message", () => {
    Presenting.shared.heardCapture = Date.now();
    Presenting.apply();
  });
  // A beat that stops (the sharing tab closed) ages out here.
  window.setInterval(Presenting.apply, Beat.Every);
  Presenting.apply();
}

/** Say "this box's screen is being shared" for as long as `track` lives.
 *  Returns the call that stops saying it; the track's end stops it too. */
export function holdCapture(track: MediaStreamTrack): () => void {
  const channel = Presenting.openChannel();
  const beat = () => {
    Presenting.shared.heardCapture = Date.now();
    channel?.postMessage("capture");
    Presenting.apply();
  };
  beat();
  const timer = window.setInterval(beat, Beat.Every);
  const release = () => {
    window.clearInterval(timer);
    channel?.close();
    track.removeEventListener("ended", release);
    Presenting.shared.heardCapture = 0;
    Presenting.apply();
  };
  track.addEventListener("ended", release);
  return release;
}
