/* Made by scripts/graph.ts from backend/graphql/credentials.graphql: change that. */

export interface Credentials {
  /** null on a build without a credential store. */
  key: string | null;
  credentials: Credential[];
}

export interface Credential {
  name: string;
  /** What it belongs to: 'login', 'mail', 'admin', 'backup', 'cloud', … */
  app: string;
  /** lososd's English sentence, for a name this page has no words for. */
  description: string;
  /** 'box' for one the box makes itself, 'owner' for one a person types. */
  source: string;
  /** Whether the sealed file is there. */
  set: boolean;
  /** Unix seconds of the last change, or null when it is not set. */
  updated: number | null;
  sealedWith: string;
  /** The units that read it. */
  services: string[];
  /** Whether a new value can be made from here. */
  rotate: boolean;
  /** For one the owner gives: the admin page where they set it. */
  pane: string | null;
  /** At boot the old file would not open, so the box made a new value. */
  remade: boolean;
  /** At boot the box sealed a value an older version kept as a plain file. */
  adopted: boolean;
}

export interface CredentialRotate {
  credential: Credential;
}
