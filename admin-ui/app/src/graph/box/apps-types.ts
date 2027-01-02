/* Made by scripts/graph.ts from backend/graphql/apps.graphql: change that. */

export interface Apps {
  available: boolean;
  reason: string | null;
  apps: InstalledApp[];
}

export interface InstalledApp {
  release: string;
  /** An app in the LosOS app format (a Compose file, from the AI builder or sent by the owner), or a chart an older box installed, which can only be removed. */
  kind: string;
  /** What the app is called on the page, when it says. */
  title: string | null;
  runAs: string;
  /** The port the box opens for it on the LAN. */
  frontPort: number;
  /** The port it listens on, once known; null for an app with no page. */
  appPort: number | null;
  phase: string;
  /** Why it failed, in the box's words. */
  message: string | null;
  /** Unix seconds. */
  updatedAt: number;
}

export interface ServicesStatus {
  services: ServiceStatus[];
}

export interface ServiceStatus {
  /** kind and id with a colon between, the one name for both kinds. */
  key: string;
  /** app or service. */
  kind: string;
  /** An app's release, or a store service's ins-…. */
  id: string;
  name: string;
  runAs: string;
  /** preparing, starting, running, failed, stopped, removing, or unknown when the box cannot tell. */
  state: string;
  /** Why it does not run, or why its update was undone, in the box's words. */
  message: string | null;
  /** The port of its page on the LAN; null for one without a page. */
  frontPort: number | null;
}

export interface ComposeAppInput {
  /** The app's name on this box; it never changes. */
  release: string;
  title?: string | null;
  /** Compose YAML or JSON. */
  compose: string;
  /** The files beside it: an object of path to text. */
  files?: unknown;
  /** The version this change started from, or `new`. With another one there by now, nothing is saved. */
  revision?: string | null;
}

export interface AppCompose {
  release: string;
  title: string | null;
  /** The Compose file as it was written. */
  compose: string;
  /** The files beside it: an object of path to text. */
  files: unknown;
  /** A name for exactly this text, sent back with a change to it. */
  revision: string;
  /** The last version that ran, when this one does not. */
  worked: ComposeText | null;
}

export interface ComposeText {
  compose: string;
  files: unknown;
}

export interface ComposeVerdict {
  /** What the box refuses, in a sentence; null when it takes the file. */
  problem: string | null;
  /** The port its page is on, when it has one. */
  port: number | null;
}

export interface AppComposeCheckInput {
  release: string;
  /** Compose YAML or JSON. */
  compose: string;
  /** The files beside it: an object of path to text. */
  files?: unknown;
}

export interface AppRemoveInput {
  release: string;
}
