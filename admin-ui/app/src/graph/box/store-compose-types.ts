/* Made by scripts/graph.ts from backend/graphql/store-compose.graphql: change that. */

import type { ComposeText } from "./apps-types";

export interface ServiceCompose {
  /** The service's ins-…. */
  id: string;
  name: string;
  /** Somebody wrote this file for the service; otherwise it is the Store's. */
  own: boolean;
  /** The Compose file as it was written. */
  compose: string;
  /** The files beside it: an object of path to text. */
  files: unknown;
  /** A name for exactly this text, sent back with a change to it. */
  revision: string;
  /** The last version that ran, when this one does not. */
  worked: ComposeText | null;
}

export interface ServiceComposeReset {
  id: string;
  own: boolean;
}

export interface ServiceComposeInput {
  /** Compose YAML or JSON. */
  compose: string;
  /** The files beside it: an object of path to text. */
  files?: unknown;
  /** The version this change started from. With another one there by now, nothing is saved. */
  revision?: string | null;
}
