/* A read-only API over the release list: GET / names the releases, and
 * GET /v0.9.1 adds what changed since the one before, or `?since=v0.8.0`. */
import { Kept } from "./kept";
import { ReleaseOrder } from "./release-order";
import type { Changes, Release, ReleaseTable } from "./release-table";
import { Reply } from "./reply";

export class Releases {
  readonly #table: ReleaseTable;
  readonly #all = new Kept<Release[]>();
  readonly #changes = new Kept<Changes>();

  constructor(table: ReleaseTable) {
    this.#table = table;
  }

  async answer(request: Request): Promise<Response> {
    if (request.method !== "GET") return Reply.error("Only GET", 405);
    const url = new URL(request.url);
    return Reply.or503(async () => {
      const all = await this.#all.get("all", () => this.#table.all());
      const name = url.pathname.slice(1);
      return name === "" ? this.#list(all) : this.#one(all, name, url.searchParams.get("since"));
    });
  }

  #list(all: Release[]): Response {
    const order = ReleaseOrder.newestFirst(all.map(({ release }) => release));
    const releases = order.map((name) => all.find(({ release }) => release === name));
    return Reply.json({ releases });
  }

  /** Only names on the list reach the database. */
  async #one(all: Release[], name: string, asked: string | null): Promise<Response> {
    const names = all.map(({ release }) => release);
    const release = all.find((one) => one.release === name);
    if (!release) return Reply.error("No such release", 404);
    if (asked !== null && !names.includes(asked)) {
      return Reply.error("No such release in `since`", 404);
    }
    const since = asked ?? ReleaseOrder.before(name, names);
    if (since === null || since === name) return Reply.json({ ...release, changes: null });
    const load = (): Promise<Changes> => this.#table.changes(name, since);
    return Reply.json({ ...release, changes: await this.#changes.get(`${name} ${since}`, load) });
  }
}
