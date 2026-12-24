/* Offering to install the web app as a PWA.
 *
 * Chromium fires `beforeinstallprompt` when the page can be installed; it is
 * kept and the browser's own mini-infobar is held back, so the page offers
 * "Install LosOS" in its own banner. Safari on iOS and iPadOS never fires it:
 * there the banner explains Share, then Add to Home Screen. Anywhere else
 * without the event (Firefox, a web view such as the LosOS app's) nothing is
 * offered. Where the browser does not trust the box's certificate it never
 * fires either, and only makes a shortcut: the banner then offers to trust
 * the box first ("trust"). Each dismissal is remembered in this browser. */

import { inLososApp } from "@/lib/desktop-app";
import { certificateRefused, subscribeCertificate } from "./trust";

export type InstallOffer = "none" | "prompt" | "ios" | "trust";

interface BeforeInstallPromptEvent extends Event {
  prompt(): Promise<void>;
  userChoice: Promise<{ outcome: "accepted" | "dismissed" }>;
}

/** Where each dismissal is remembered. */
enum Dismissed {
  Install = "losos.installOffer.dismissed",
  Trust = "losos.installOffer.trustDismissed",
}

let deferred: BeforeInstallPromptEvent | null = null;
let offer: InstallOffer = "none";
let listening = false;
const listeners = new Set<() => void>();

function dismissed(key: Dismissed): boolean {
  try {
    return window.localStorage.getItem(key) === "1";
  } catch {
    return false;
  }
}

export function dismissInstallOffer(): void {
  try {
    window.localStorage.setItem(offer === "trust" ? Dismissed.Trust : Dismissed.Install, "1");
  } catch {
    /* private window: hidden for this page only */
  }
  setOffer("none");
}

function installed(): boolean {
  if (typeof window === "undefined") return false;
  const standalone = window.matchMedia?.("(display-mode: standalone)").matches === true;
  const iosStandalone = (navigator as Navigator & { standalone?: boolean }).standalone === true;
  return standalone || iosStandalone || inLososApp();
}

/** iOS or iPadOS, including an iPad that calls itself a Mac but has touch. */
export function isIos(nav: Pick<Navigator, "userAgent" | "platform" | "maxTouchPoints"> = navigator): boolean {
  if (/iPhone|iPad|iPod/.test(nav.userAgent)) return true;
  return nav.platform === "MacIntel" && nav.maxTouchPoints > 1;
}

function compute(): InstallOffer {
  // Before `installed()`: a shortcut window of an untrusted box is one too.
  if (certificateRefused()) return dismissed(Dismissed.Trust) ? "none" : "trust";
  if (dismissed(Dismissed.Install) || installed()) return "none";
  if (deferred !== null) return "prompt";
  if (isIos()) return "ios";
  return "none";
}

function setOffer(next: InstallOffer): void {
  if (next === offer) return;
  offer = next;
  for (const fn of listeners) fn();
}

export function getInstallOffer(): InstallOffer {
  return offer;
}

export function subscribeInstallOffer(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

/** Start listening. Must run early: the event can fire before React mounts. */
export function watchInstallPrompt(): void {
  if (listening || typeof window === "undefined") return;
  listening = true;
  window.addEventListener("beforeinstallprompt", (event) => {
    event.preventDefault();
    deferred = event as BeforeInstallPromptEvent;
    setOffer(compute());
  });
  subscribeCertificate(() => setOffer(compute()));
  window.addEventListener("appinstalled", () => {
    deferred = null;
    dismissInstallOffer();
  });
  setOffer(compute());
}

/** Show the browser's install prompt. Resolves to whether it was accepted. */
export async function promptInstall(): Promise<boolean> {
  const event = deferred;
  if (event === null) return false;
  deferred = null;
  try {
    await event.prompt();
    const { outcome } = await event.userChoice;
    if (outcome === "accepted") {
      dismissInstallOffer();
      return true;
    }
  } catch {
    /* the prompt could not be shown */
  }
  setOffer(compute());
  return false;
}
