/* Writes the typed GraphQL functions of every area in graph/areas.ts.
 *
 *   bun run graph            write src/graph/<area>/
 *   bun run graph --check    write nothing, fail when a file is out of date */

import { Glob } from "bun";
import { type Area, areas, schemaRoot } from "./graph/areas";
import { readSchema } from "./graph/schema";
import { Writer } from "./graph/write";

const pages = `${import.meta.dir}/../src/graph`;

/** The names of the area's files that differ from its schema. */
export async function stale(area: Area): Promise<string[]> {
  const folder = `${pages}/${area.name}`;
  const written = new Writer(area, await readSchema(`${schemaRoot()}/${area.schema}`)).all();
  const kept = await Array.fromAsync(new Glob("*.ts").scan({ cwd: folder })).catch(() => []);
  const differ = kept.filter((name) => !written.has(name));
  for (const [name, text] of written) {
    const file = Bun.file(`${folder}/${name}`);
    if (!(await file.exists()) || (await file.text()) !== text) differ.push(name);
  }
  return differ.sort();
}

async function write(area: Area): Promise<void> {
  const folder = `${pages}/${area.name}`;
  const written = new Writer(area, await readSchema(`${schemaRoot()}/${area.schema}`)).all();
  for (const name of await stale(area)) {
    const text = written.get(name);
    if (text === undefined) await Bun.file(`${folder}/${name}`).delete();
    else await Bun.write(`${folder}/${name}`, text);
  }
}

if (import.meta.main) {
  for (const area of areas) {
    if (!Bun.argv.includes("--check")) await write(area);
    const differ = await stale(area);
    if (differ.length > 0) throw new Error(`src/graph/${area.name} is out of date, run bun run graph: ${differ.join(", ")}`);
  }
}
