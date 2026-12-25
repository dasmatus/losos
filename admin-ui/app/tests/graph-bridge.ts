/* GraphQL for the browser checks. A check answers the box's routes with
 * page.route, one stub each; this answers a page's GraphQL request by
 * calling the route its field names, as the box does, so the same stub
 * serves both. It runs inside the page, where the stubs are. */

import type { BrowserContext } from 'playwright';
import { areas, schemaRoot } from '../scripts/graph/areas.ts';
import { type Member, readSchema, type SchemaFile } from '../scripts/graph/schema.ts';
import { answerInPage } from './graph-page.ts';

/** One area, as plain data for the page. */
export interface BridgeArea {
  base: string;
  endpoint: string;
  /** Each root field's route and the type it answers with. */
  roots: Record<string, { method: string; path: string; type: string; given: Record<string, BridgeMember> }>;
  /** Each type's fields. */
  types: Record<string, Record<string, BridgeMember>>;
}

/** What a field or an argument holds, and whether it is always there. */
export interface BridgeMember {
  type: string;
  required: boolean;
  list: boolean;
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

  private static plain(files: SchemaFile[]): Pick<BridgeArea, 'roots' | 'types'> {
    const roots: BridgeArea['roots'] = {};
    const types: BridgeArea['types'] = {};
    for (const file of files) {
      for (const root of file.roots) {
        roots[root.name] = { method: root.method, path: root.path, type: root.type.name, given: Bridge.members(root.given) };
      }
      for (const type of file.types) types[type.name] = Bridge.members(type.members);
    }
    return { roots, types };
  }

  private static members(members: Member[]): Record<string, BridgeMember> {
    return Object.fromEntries(
      members.map(({ name, type }) => [name, { type: type.name, required: type.required, list: type.item !== null }]),
    );
  }
}

export async function bridgeGraphs(context: BrowserContext): Promise<void> {
  await context.addInitScript(answerInPage, await Bridge.areas());
}

/** The same for a check without a browser: `rest` answers the routes. */
export async function bridgeFetch(rest: typeof fetch): Promise<void> {
  const storage = { getItem: () => null };
  const page = Object.assign({ sessionStorage: storage }, globalThis.window, { fetch: rest });
  globalThis.window = page as unknown as Window & typeof globalThis;
  globalThis.location ??= { href: 'http://box.test/' } as Location;
  answerInPage(await Bridge.areas());
  globalThis.fetch = page.fetch;
}
