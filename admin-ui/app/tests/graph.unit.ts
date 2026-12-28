/* The GraphQL client: src/graph/ is what scripts/graph.ts makes of the
 * schemas today, and a refused field throws what the page can read. */

import { Glob } from 'bun';
import { stale } from '../scripts/graph.ts';
import { areas } from '../scripts/graph/areas.ts';
import { readFile } from '../scripts/graph/schema.ts';
import { Writer } from '../scripts/graph/write.ts';
import { Graph, type GraphAnswer } from '../src/graph/client.ts';
import assert from './assert.ts';

for (const area of areas) {
  assert.deepEqual(await stale(area), [], `src/graph/${area.name} is out of date: run \`bun run graph\``);
  const made = await Array.fromAsync(new Glob('*.ts').scan({ cwd: `src/graph/${area.name}` }));
  assert.ok(made.length > 0, `src/graph/${area.name} is empty`);
}

const file = readFile(
  'tree',
  `extend type Query {
    "A folder, with the folders in it."
    folder(path: String!, deep: Int): Folder @route(is: "GET /api/folders/{path}")
  }
  type Folder { name: String! inside: [Folder!]! owner: Owner extra: JSON }
  type Owner { name: String }
  input Unused { size: Float }`,
);
const [area] = areas;
assert.ok(area !== undefined);
const written = new Writer(area, [file]).all();
const calls = written.get('tree.ts') ?? '';
const types = written.get('tree-types.ts') ?? '';
assert.ok(calls.includes('folder<T = Folder | null>(given: { path: string; deep?: number | null }, options: AskOptions'), calls);
assert.ok(calls.includes('query folder($path: String!, $deep: Int) { folder(path: $path, deep: $deep) {'), calls);
assert.equal(calls.split('inside {').length - 1, 3, 'a type inside itself is asked for four deep');
assert.ok(types.includes('inside: Folder[];') && types.includes('owner: Owner | null;'), types);
assert.ok(types.includes('extra: unknown;') && types.includes('size?: number | null;'), types);
assert.throws(() => readFile('enum', 'enum Mode { local }'), /expected type/);

class Refused extends Error {
  readonly #status: number;
  get status() { return this.#status; }
  readonly #details: Record<string, unknown>;
  get details() { return this.#details; }
  constructor(
    status: number,
    message: string,
    details: Record<string, unknown>,
  ) {
    super(message);
    this.#status = status;
    this.#details = details;
  }
}

function answering(answer: GraphAnswer): Graph<object> {
  return new Graph({
    send: async () => answer,
    refusal: (status, message, details) => new Refused(status, message, details),
  });
}

async function thrownBy(answer: GraphAnswer): Promise<Refused> {
  try {
    await answering(answer).ask('field', '{ field }', {}, {});
  } catch (error) {
    return error as Refused;
  }
  throw new Error('nothing was thrown');
}

assert.equal(await answering({ data: { field: 7 } }).ask('field', '{ field }', {}, {}), 7);
const refused = await thrownBy({
  data: null,
  errors: [{ message: 'no edge in reach', extensions: { status: 409, edgeRequired: true } }],
});
assert.equal(refused.status, 409);
assert.equal(refused.message, 'no edge in reach');
assert.deepEqual(refused.details, { edgeRequired: true });
assert.equal((await thrownBy({ data: null, errors: [{ message: 'the answer has no mode' }] })).status, 500);
console.log('graph: ok');
