// A door to each box's own pages, on this computer only: 127.0.0.1:4401 is
// alpha, 4402 beta, 4403 gamma. The box asks for its spare key, and the door
// shows it, so the owner's pages open with one click. The boxes and their
// keys are gone when the run is over.
export type Key = { box: string; port: number; key: string };

// Settings remembers "Open all" in the browser: with it set, the page shows
// the combined storage without another click.
enum Way {
  In = "/way-in",
  Claim = "/api/setup/claim",
  Page = `<script>localStorage.setItem("losos-settings-folds", "open"); location.replace("/storage")</script>`,
}

export class Doors {
  private open = new Map<string, string>();

  constructor(private readonly dir: string, private readonly first: number) {}

  /** The addresses by box, once the walk has written the keys down. */
  async addresses(): Promise<Record<string, string>> {
    const file = Bun.file(`${this.dir}/keys.json`);
    if (this.open.size === 0 && (await file.exists())) {
      const keys: Key[] = await file.json().catch(() => []);
      for (const [i, key] of keys.entries()) this.unlock(key, this.first + i);
    }
    return Object.fromEntries(this.open);
  }

  private unlock({ box, port, key }: Key, at: number): void {
    Bun.serve({ hostname: "127.0.0.1", port: at, idleTimeout: 120, fetch: (req) => Doors.pass(req, port, key) });
    this.open.set(box, `http://127.0.0.1:${at}${Way.In}`);
  }

  private static async pass(req: Request, port: number, key: string): Promise<Response> {
    const { pathname, search, host } = new URL(req.url);
    if (pathname === Way.In) return new Response(Way.Page, { headers: { "Content-Type": "text/html" } });
    // Nobody has claimed a demo box. Told so before it hears who is signed in,
    // the page would open the first-run setup and stay there.
    if (pathname === Way.Claim) return Response.json({ claimed: true });
    const headers = new Headers(req.headers);
    if (pathname.startsWith("/api/")) headers.set("Authorization", `Bearer ${key}`);
    headers.set("Host", host);
    const body = req.body ? await req.arrayBuffer() : undefined;
    try {
      const got = await fetch(`http://127.0.0.1:${port}${pathname}${search}`, { method: req.method, headers, body, redirect: "manual" });
      const back = new Headers(got.headers);
      // fetch has unpacked the body already.
      for (const name of ["content-encoding", "content-length", "transfer-encoding"]) back.delete(name);
      return new Response(got.body, { status: got.status, headers: back });
    } catch {
      return new Response("This box has no power.", { status: 503 });
    }
  }
}
