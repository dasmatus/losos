/* GraphQL for the browser checks. A check answers the box's routes with
 * page.route, one stub each; this answers a page's GraphQL request by
 * calling the route its field names, as the box does, so the same stub
 * serves both. It runs inside the page, where the stubs are. */

import type { BrowserContext } from 'playwright';
import { areas, schemaRoot } from '../scripts/graph/areas.ts';
import { readSchema, type SchemaFile } from '../scripts/graph/schema.ts';
import { answerInPage } from './graph-page.ts';
import { checkInPage, type Takes, takesOf } from './graph-variables.ts';

/** One area, as plain data for the page. */
export interface BridgeArea {
  base: string;
  endpoint: string;
  /** Each root field's route and the type it answers with. */
  roots: Record<string, { method: string; path: string; type: string }>;
  /** Each type's fields: what they hold and whether they are always there. */
  types: Record<string, Record<string, { type: string; required: boolean }>>;
  takes: Takes;
}

class Bridge {
  private static made: Promise<BridgeArea[]> | null = null;

  static areas(): Promise<BridgeArea[]> {
    Bridge.made ??= Promise.all(
      areas.map(async ({ base, endpoint, schema }) => ({
        base,
        endpoint,
        ...Bridge.plain(await readSchema(`${schemaRoot()}/${schema}`)),
      })),
    );
    return Bridge.made;
  }

  private static plain(files: SchemaFile[]): Pick<BridgeArea, 'roots' | 'types' | 'takes'> {
    const roots: BridgeArea['roots'] = {};
    const types: BridgeArea['types'] = {};
    for (const file of files) {
      for (const root of file.roots) roots[root.name] = { method: root.method, path: root.path, type: root.type.name };
      for (const type of file.types) {
        const members = type.members.map((m) => [m.name, { type: m.type.name, required: m.type.required }] as const);
        types[type.name] = Object.fromEntries(members);
      }
    }
    return { roots, types, takes: takesOf(files) };
  }
}

export async function bridgeGraphs(context: BrowserContext): Promise<void> {
  await context.addInitScript(checkInPage);
  await context.addInitScript(answerInPage, await Bridge.areas());
}
