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

export interface ComposeAppInput {
  /** The app's name on this box; it never changes. */
  release: string;
  title?: string | null;
  /** Compose YAML or JSON. */
  compose: string;
  /** The files beside it: an object of path to text. */
  files?: unknown;
}

export interface AppRemoveInput {
  release: string;
}
