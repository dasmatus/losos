/* The first frame of a picture that plays, for prefers-reduced-motion. */

enum Size {
  /** Longest side of the frame kept, in pixels. */
  Longest = 1920,
}

export class StillFrame {
  private static readonly query = "(prefers-reduced-motion: reduce)";
  /** The last frame made: a person has one background. */
  private static last: { url: string; still: string } | null = null;

  /** Whether the person asked for less motion. */
  static wanted(): boolean {
    return window.matchMedia(StillFrame.query).matches;
  }

  /** Call `changed` whenever that answer changes. Returns what stops it. */
  static onChange(changed: () => void): () => void {
    const query = window.matchMedia(StillFrame.query);
    query.addEventListener("change", changed);
    return () => query.removeEventListener("change", changed);
  }

  /** The frame of `url`, if it is made already. */
  static ready(url: string): string | undefined {
    return StillFrame.last?.url === url ? StillFrame.last.still : undefined;
  }

  /** The first frame of `url` as a data: URL, or null when the picture
   *  cannot be read. */
  static async of(url: string): Promise<string | null> {
    try {
      const picture = new Image();
      picture.src = url;
      await picture.decode();
      const scale = Math.min(1, Size.Longest / Math.max(picture.naturalWidth, picture.naturalHeight));
      const canvas = document.createElement("canvas");
      canvas.width = Math.max(1, Math.round(picture.naturalWidth * scale));
      canvas.height = Math.max(1, Math.round(picture.naturalHeight * scale));
      canvas.getContext("2d")?.drawImage(picture, 0, 0, canvas.width, canvas.height);
      const still = canvas.toDataURL("image/webp", 0.9);
      StillFrame.last = { url, still };
      return still;
    } catch {
      return null;
    }
  }
}
