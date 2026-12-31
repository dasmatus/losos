/** Postgres through Neon's SQL over HTTP: one request for each statement. */
export class Sql {
  readonly #address: string;
  readonly #endpoint: string;

  constructor(address: string | undefined) {
    if (!address) throw new Error("DATABASE_URL is not set");
    this.#address = address;
    const host = new URL(address).hostname.replace(/^[^.]+\./, "api.");
    this.#endpoint = `https://${host}/sql`;
  }

  /** Runs a statement and gives its rows, every value as text. */
  async run(query: string, params: string[] = []): Promise<Record<string, string | null>[]> {
    const answer = await fetch(this.#endpoint, {
      method: "POST",
      headers: {
        "Neon-Connection-String": this.#address,
        "Neon-Raw-Text-Output": "true",
        "Neon-Array-Mode": "false",
      },
      body: JSON.stringify({ query, params }),
      signal: AbortSignal.timeout(30_000),
    });
    const body = (await answer.json()) as {
      rows?: Record<string, string | null>[];
      message?: string;
    };
    if (!answer.ok || !body.rows) {
      throw new Error(`the database answered ${answer.status}: ${body.message ?? "no rows"}`);
    }
    return body.rows;
  }

  /** The rows of a SELECT with their types, which Postgres writes as JSON. */
  async select<Row>(query: string, params: string[] = []): Promise<Row[]> {
    const whole = `SELECT coalesce(json_agg(answer_row), '[]') AS json FROM (${query}) AS answer_row`;
    const [row] = await this.run(whole, params);
    return JSON.parse(row?.["json"] ?? "[]") as Row[];
  }
}
