/* The lock every page of this box holds while it shares the screen, so a
 * page opened meanwhile can ask at once instead of waiting for the next
 * word on the channel (lib/presenting.ts). The browser lets it go with the
 * page, a crash included. React free: src/theme-boot.ts carries it. */

enum Lock {
  Name = "losos-capture",
}

enum Wait {
  /** A browser that cannot answer: longer than one beat of a sharing page. */
  Unanswered = 2000,
}

export class CaptureLock {
  /** Whether a page of this origin could share the screen at all: only a
   *  secure page may, and all pages of one origin are alike in that. */
  static get possible(): boolean {
    return globalThis.isSecureContext === true;
  }

  /** Whether a page shares the screen now. */
  static async held(): Promise<boolean> {
    try {
      const { held } = await navigator.locks.query();
      return held?.some((lock) => lock.name === Lock.Name) === true;
    } catch {
      await new Promise((resolve) => setTimeout(resolve, Wait.Unanswered));
      return false;
    }
  }

  /** Hold it until the returned function is called; `granted` runs once it
   *  is there for others to see. */
  static hold(granted: () => void): () => void {
    const { promise, resolve } = Promise.withResolvers<void>();
    let wanted = true;
    const kept = () => {
      if (wanted) granted();
      return promise;
    };
    void globalThis.navigator?.locks?.request(Lock.Name, { mode: "shared" }, kept).catch(() => undefined);
    return () => {
      wanted = false;
      resolve();
    };
  }
}
