/* Neon calls this once a day to keep the proxy's totals; anyone may read what
 * was found and missing on each day with a GET. */
import type { parseTriggerDelivery } from "@neon/functions/triggers";
import { Days, type Day, type Snapshot } from "./days";
import { Kept } from "./kept";
import { Reply } from "./reply";
import { Source } from "./source";
import type { Sql } from "./sql";

export class History {
  readonly #sql: Sql;
  readonly #parse: typeof parseTriggerDelivery;
  readonly #kept = new Kept<Day[]>();

  constructor(sql: Sql, parse: typeof parseTriggerDelivery) {
    this.#sql = sql;
    this.#parse = parse;
  }

  async answer(request: Request): Promise<Response> {
    if (request.method === "POST") return this.#deliver(request);
    if (request.method !== "GET") return Reply.error("Only GET", 405);
    if (new URL(request.url).pathname !== "/") return Reply.error("Not found", 404);
    return Reply.or503(async () =>
      Reply.json({ days: await this.#kept.get("days", () => this.#days()) }),
    );
  }

  /** Neon takes the trigger's header off everybody else's requests. */
  async #deliver(request: Request): Promise<Response> {
    const parsed = await this.#parse(request);
    if (!parsed.ok) return Reply.error(parsed.error, parsed.error === "invalid_body" ? 400 : 401);
    const { invocation } = parsed;
    if (invocation.type !== "schedule") return Reply.error("Only a schedule", 400);
    const day = new Date(invocation.data.scheduledAt).toISOString().slice(0, 10);
    // Anything but a 2xx makes Neon try again later.
    return Reply.or503(async () => {
      const kept = await this.#keep(day);
      console.log(`kept ${day}: ${kept.found} found, ${kept.missing} missing`);
      return Reply.json({ day, ...kept });
    });
  }

  async #keep(day: string): Promise<Pick<Snapshot, "since" | "found" | "missing">> {
    const answer = await fetch(Source.Stats, { signal: AbortSignal.timeout(120_000) });
    if (!answer.ok) throw new Error(`the proxy answered ${answer.status}`);
    const totals = Days.read((await answer.json()) as Record<string, unknown>);
    await this.#sql.run(`CREATE TABLE IF NOT EXISTS losos_ghcr_cache_days (
      repository text, day date, taken_at timestamptz NOT NULL DEFAULT now(),
      since bigint NOT NULL, found bigint NOT NULL, missing bigint NOT NULL,
      PRIMARY KEY (repository, day))`);
    // A delivery can come twice. The first snapshot of a day stays.
    await this.#sql.run(
      `INSERT INTO losos_ghcr_cache_days (repository, day, since, found, missing)
      VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING`,
      [Source.Repository, day, ...[totals.since, totals.found, totals.missing].map(String)],
    );
    this.#kept.forget();
    return totals;
  }

  async #days(): Promise<Day[]> {
    const snapshots = await this.#sql.select<Snapshot>(
      `SELECT day, taken_at, since, found, missing FROM losos_ghcr_cache_days
      WHERE repository = $1 ORDER BY taken_at`,
      [Source.Repository],
    );
    return Days.between(snapshots);
  }
}
