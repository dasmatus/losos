/* Made by scripts/graph.ts from backend/graphql/pins.graphql: change that. */

export interface Pins {
  pins: Pin[];
  /** The most the box keeps. */
  limit: number;
}

export interface Pin {
  /** tile, app, service, file, repo, issue or project. The keys of the other kinds are null. */
  kind: string;
  app: string | null;
  release: string | null;
  /** A store service, as storeInstalled names it. */
  install: string | null;
  id: number | null;
  path: string | null;
  folder: boolean | null;
  owner: string | null;
  name: string | null;
  key: string | null;
}

export interface PinsSetInput {
  pins: PinInput[];
}

export interface PinInput {
  /** tile (app), app (release), service (install), file (id, path, folder), repo (owner, name), issue (key) or project (key). */
  kind: string;
  app?: string | null;
  release?: string | null;
  install?: string | null;
  id?: number | null;
  path?: string | null;
  folder?: boolean | null;
  owner?: string | null;
  name?: string | null;
  key?: string | null;
}
