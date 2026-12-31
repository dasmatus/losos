/* The second window of a presentation. It has no page of its own: the
 * editor's page draws into it, so both windows are always on one slide. */

import { appSlides } from "@/lib/desktop-app";
import type { ScreenSeen } from "./screens";

/** Opens an empty window dressed as this page, over `where` if the
 * browser may choose. Null when the browser holds it back. */
export function openSideWindow(title: string, where: ScreenSeen | null): Window | null {
  const at = where === null ? "width=1280,height=720" : `left=${where.availLeft},top=${where.availTop},width=${where.availWidth},height=${where.availHeight}`;
  const side = window.open("about:blank", "", `popup,${at}`);
  if (side === null) return null;
  dress(side);
  side.document.title = title;
  return side;
}

/** Closes it. In the LosOS app the window is the app's to close. */
export function closeSideWindow(side: Window | null): void {
  if (side === null) return;
  const app = appSlides();
  if (app === null) side.close();
  else app.slidesOver();
}

/** The page's styles, theme and language, in the other window. The rules
 * are copied, not loaded again, so it is never seen without them. */
function dress(side: Window): void {
  const { document: doc, CSSStyleSheet: Sheet } = side as Window & typeof globalThis;
  for (const { name, value } of document.documentElement.attributes) doc.documentElement.setAttribute(name, value);
  doc.adoptedStyleSheets = [...document.styleSheets].map((from) => {
    const sheet = new Sheet({ baseURL: from.href ?? location.href, media: from.media.mediaText });
    sheet.replaceSync([...from.cssRules].map((rule) => rule.cssText).join("\n"));
    return sheet;
  });
}
