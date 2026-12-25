/* Made by scripts/graph.ts from backend/graphql/config.graphql: change that. */

export interface Config {
  enabled: boolean;
  repository: ConfigRepository | null;
  head: ConfigHead | null;
  log: ConfigLogEntry[];
  sync: ConfigSync;
  upstream: ConfigUpstream;
  /** The mesh's own configuration folder; null when this box follows none. */
  mesh: ConfigMesh | null;
}

export interface ConfigRepository {
  owner: string;
  name: string;
  /** The repository's page on this box: /repos/<owner>/<name>. */
  url: string;
  /** The URL lososd pushes to (loopback; not for the owner). */
  clone: string;
  viaServer: boolean;
}

export interface ConfigHead {
  sha: string;
  branch: string;
}

export interface ConfigLogEntry {
  sha: string;
  /** ISO 8601 committer date. */
  when: string;
  subject: string;
}

export interface ConfigSync {
  state: string;
  detail: string;
  syncedAt: string | null;
  remoteHead: string | null;
}

export interface ConfigUpstream {
  url: string | null;
  branch: string | null;
  report: ConfigUpdateReport;
}

export interface ConfigUpdateReport {
  state: string;
  detail: string;
  syncedAt: string | null;
  /** The published commit the last look fetched. */
  remoteHead: string | null;
}

export interface ConfigMesh {
  /** The hivemind socket the folder is reached through. */
  hivemind: string;
  /** This box's name in the folder. */
  box: string;
  /** This box's signing key, `ed25519:<base64>`, to enrol on the other boxes. */
  key: string | null;
  /** The keys this box takes the mesh's word from. */
  trusted: string[];
  report: ConfigSync;
}

export interface ConfigUpdate {
  /** The rebuild's id, or null when the box was up to date or could not take the update. */
  job: string | null;
  enabled: boolean;
  repository: ConfigRepository | null;
  head: ConfigHead | null;
  log: ConfigLogEntry[];
  sync: ConfigSync;
  upstream: ConfigUpstream;
  /** The mesh's own configuration folder; null when this box follows none. */
  mesh: ConfigMesh | null;
}
