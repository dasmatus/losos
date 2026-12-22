/* Puts a person's background picture on the page: two CSS custom
 * properties and a class on <html>, which styles/index.css paints from.
 * CSSOM writes only, the ones `style-src 'self'` allows.
 *
 * A GIF plays, as any CSS background does, and CSS has no way to stop one.
 * For a person who asked for less motion its first frame is drawn once on a
 * canvas and that is the background, a data: URL the CSP's img-src takes. */

import { StillFrame } from "./still-frame";

export interface Picture {
  readonly url: string;
  /** It may play: a GIF or a WebP. */
  readonly moving: boolean;
  /** Percent of the page's ground colour over it. */
  readonly veil: number;
}

enum Mark {
  Image = "--losos-bg-image",
  Veil = "--losos-bg-veil",
  Class = "has-bg",
}

export class Wallpaper {
  private static shown: Picture | null = null;
  private static following = false;

  /** Show `picture`, or the plain ground for null. Cheap to repeat. */
  static paint(picture: Picture | null): void {
    if (typeof document === "undefined") return;
    Wallpaper.shown = picture;
    if (picture === null) {
      Wallpaper.clear();
      return;
    }
    Wallpaper.followMotion();
    if (!picture.moving || !StillFrame.wanted()) {
      Wallpaper.show(picture.url, picture.veil);
      return;
    }
    const ready = StillFrame.ready(picture.url);
    if (ready !== undefined) {
      Wallpaper.show(ready, picture.veil);
      return;
    }
    // The plain ground until the frame is there, never the moving picture.
    Wallpaper.clear();
    void StillFrame.of(picture.url).then((still) => {
      if (still !== null && Wallpaper.shown?.url === picture.url) Wallpaper.paint(Wallpaper.shown);
    });
  }

  private static show(url: string, veil: number): void {
    const root = document.documentElement;
    root.style.setProperty(Mark.Image, `url("${url.replace(/["\\]/g, "")}")`);
    root.style.setProperty(Mark.Veil, String(veil / 100));
    root.classList.add(Mark.Class);
  }

  private static clear(): void {
    const root = document.documentElement;
    root.style.removeProperty(Mark.Image);
    root.style.removeProperty(Mark.Veil);
    root.classList.remove(Mark.Class);
  }

  /** The setting can change while the page is open. */
  private static followMotion(): void {
    if (Wallpaper.following) return;
    Wallpaper.following = true;
    StillFrame.onChange(() => Wallpaper.paint(Wallpaper.shown));
  }
}
