/* The blob: URLs chat has made (chat/media.ts). A URL keeps its bytes in
 * the browser until it is revoked, so each is held by the parts of the page
 * that show it. What nobody shows any more stays for a while, for a room
 * gone back to, and the oldest of it goes once there is too much. */

export enum Unshown {
  /** How many bytes nobody shows may stay. */
  MaxBytes = 67_108_864,
}

export interface HeldMedia {
  url: Promise<string>;
  /** Say that this part of the page shows it no more. Once is enough. */
  release: () => void;
}

interface Entry {
  url: Promise<string>;
  /** Null until the bytes are here. */
  made: { url: string; bytes: number } | null;
  users: number;
}

export class MediaCache {
  readonly #entries = new Map<string, Entry>();

  hold(key: string, load: () => Promise<Blob>): HeldMedia {
    const entry = this.#entries.get(key) ?? this.#add(key, load);
    entry.users += 1;
    let held = true;
    const release = () => {
      if (!held) return;
      held = false;
      entry.users -= 1;
      if (entry.users > 0 || this.#entries.get(key) !== entry) return;
      // Last in the map: the one shown most recently goes last.
      this.#entries.delete(key);
      this.#entries.set(key, entry);
      this.#trim();
    };
    return { url: entry.url, release };
  }

  #add(key: string, load: () => Promise<Blob>): Entry {
    const entry: Entry = { url: Promise.resolve(""), made: null, users: 0 };
    entry.url = load().then((blob) => {
      entry.made = { url: URL.createObjectURL(blob), bytes: blob.size };
      if (entry.users === 0) this.#trim();
      return entry.made.url;
    });
    entry.url.catch(() => this.#entries.delete(key));
    this.#entries.set(key, entry);
    return entry;
  }

  #trim(): void {
    const unshown = [...this.#entries].filter(([, entry]) => entry.users === 0 && entry.made !== null);
    let bytes = unshown.reduce((sum, [, entry]) => sum + (entry.made?.bytes ?? 0), 0);
    for (const [key, entry] of unshown) {
      if (bytes <= Unshown.MaxBytes || entry.made === null) return;
      bytes -= entry.made.bytes;
      URL.revokeObjectURL(entry.made.url);
      this.#entries.delete(key);
    }
  }
}
