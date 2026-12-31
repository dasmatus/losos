import { Sql } from "../src/sql";

/** Keeps the statements and answers each SELECT with the next of `rows`. */
export class FakeSql extends Sql {
  readonly #asked: string[][] = [];
  readonly #rows: unknown[][];

  constructor(rows: unknown[][]) {
    super("postgres://nobody@ep-test.example.com/none");
    this.#rows = rows;
  }

  asked(): string[][] {
    return this.#asked;
  }

  override async run(query: string, params: string[] = []): Promise<Record<string, string>[]> {
    this.#asked.push([query, ...params]);
    if (!query.startsWith("SELECT")) return [];
    const rows = this.#rows.shift();
    if (!rows) throw new Error("the database is away");
    return [{ json: JSON.stringify(rows) }];
  }
}
