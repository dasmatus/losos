import * as React from "react";

/* A ringing call as a notice of the computer's own, while this tab is out
 * of sight and the person allowed notices. Its tag is the call, so several
 * tabs show one. A click brings the tab forward, where the card waits: a
 * page cannot put icon-only buttons on a notice. */
export function useDesktopRing(call: string, title: string, body: string | undefined): void {
  React.useEffect(() => {
    if (typeof Notification === "undefined" || Notification.permission !== "granted") return;
    let notice: Notification | null = null;
    const show = (): void => {
      if (!document.hidden) {
        notice?.close();
        notice = null;
        return;
      }
      if (notice !== null) return;
      try {
        notice = new Notification(title, { tag: `call-${call}`, requireInteraction: true, ...(body !== undefined ? { body } : {}) });
        notice.onclick = () => window.focus();
      } catch {
        /* Android's Chrome has none from a page: the card and the sound do */
      }
    };
    show();
    document.addEventListener("visibilitychange", show);
    return () => {
      document.removeEventListener("visibilitychange", show);
      notice?.close();
    };
  }, [call, title, body]);
}
