import * as React from "react";

/* Whether this browser trusts the box's certificate.
 *
 * A page on https whose certificate warning was clicked through still counts
 * as a secure context, so the page cannot ask the browser directly. Chromium
 * refuses that page's service worker, though ("An SSL certificate error
 * occurred when fetching the script"), and won't install it as an app; that
 * refusal is the signal (src/offline/register.ts). */

let refused = false;
const listeners = new Set<() => void>();

export function certificateRefused(): boolean {
  return refused;
}

export function subscribeCertificate(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

/** Record a refused registration; whether it was the certificate's fault. */
export function noteRegistrationError(error: unknown): boolean {
  const certificate =
    error instanceof Error && error.name === "SecurityError" && /certificate/i.test(error.message);
  if (certificate && !refused) {
    refused = true;
    for (const fn of listeners) fn();
  }
  return certificate;
}

/** On https, and the browser trusts the certificate as far as we can tell. */
export function useTrustedHttps(): boolean {
  const refusedNow = React.useSyncExternalStore(subscribeCertificate, certificateRefused, () => false);
  return !refusedNow && window.isSecureContext && window.location.protocol === "https:";
}
