/* Made by scripts/graph.ts from backend/graphql/user-apps.graphql: change that. */

export interface UserApps {
  apps: UserAppSummary[];
  limits: UserAppsLimits;
}

export interface UserAppSummary {
  id: string;
  name: string;
  summary: string | null;
  /** Unix seconds. */
  createdAt: number;
  /** Unix seconds. */
  updatedAt: number;
}

export interface UserAppsLimits {
  apps: number;
  nameChars: number;
  sourceBytes: number;
  dataBytes: number;
}

export interface UserAppRead {
  app: UserApp;
}

export interface UserApp {
  prompt: string | null;
  /** The JSX the owner keeps. */
  source: string;
  /** The script the app frame runs. */
  code: string;
  /** Absent until the box's first sync after the app was saved. */
  repo: UserAppRepo | null;
  id: string;
  name: string;
  summary: string | null;
  /** Unix seconds. */
  createdAt: number;
  /** Unix seconds. */
  updatedAt: number;
}

export interface UserAppRepo {
  /** `owner/name`, once the box has made it. */
  name: string | null;
  /** `synced`, `local`, `diverged` or `refused`. */
  state: string;
  detail: string | null;
}

export interface AppData {
  /** Lists by name. An entry's own createdAt is in milliseconds, unlike the app's. */
  collections: unknown;
  /** Single values by name. */
  stored: unknown;
}

export interface AppDataOpInput {
  /** add, update, remove, replace or set. */
  op: string;
  /** For all but set. */
  collection?: string | null;
  /** The entry to add, the keys to change on update, or the value to set. */
  value?: unknown;
  /** The entry, for update and remove. */
  id?: string | null;
  /** The whole new list, for replace. */
  items?: unknown[] | null;
  /** The name to set. */
  key?: string | null;
}

export interface UserAppSave {
  app: UserApp;
  problems: string[];
}

export interface UserAppSaveInput {
  /** The app to replace; a new one when left out. */
  id?: string | null;
  name: string;
  summary?: string | null;
  prompt?: string | null;
  source: string;
}

export interface UserAppCheck {
  code: string | null;
  problems: string[];
}

export interface UserAppCheckInput {
  source: string;
}

export interface UserAppRemove {
  deleted: boolean;
}
