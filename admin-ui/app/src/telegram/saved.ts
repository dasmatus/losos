/* The boxes opened from Telegram, the last one first. They stay in this
 * device's web view: Telegram's own storage would hand it the addresses. */

enum Kept {
  Boxes = "losos-telegram-boxes",
}

enum Limit {
  Boxes = 20,
}

export class Saved {
  static load(): string[] {
    try {
      const list: unknown = JSON.parse(localStorage.getItem(Kept.Boxes) ?? "[]");
      return Array.isArray(list) ? list.filter((url) => typeof url === "string") : [];
    } catch {
      return [];
    }
  }

  static remember(url: string): void {
    const list = [url, ...Saved.load().filter((kept) => kept !== url)].slice(0, Limit.Boxes);
    try {
      localStorage.setItem(Kept.Boxes, JSON.stringify(list));
    } catch {
      /* Without storage the box is typed again next time. */
    }
  }
}
