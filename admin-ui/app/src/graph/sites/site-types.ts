/* Made by scripts/graph.ts from backend/graphql-kb/site.graphql: change that. */

import type { Vault } from "./note-types-types";

export interface Sites {
  sites: SiteListed[];
  hits: SiteHit[];
}

export interface SiteListed {
  slug: string;
  title: string;
  /** `anyone`, or `box` for people signed in to this box. */
  audience: string;
  /** How many notes it has. */
  notes: number;
  /** Unix seconds, or null for a site with no notes. */
  updated: number | null;
  /** Whether the reader is the one who published it. */
  mine: boolean;
}

export interface SiteHit {
  slug: string;
  /** The title of the knowledge base. */
  site: string;
  path: string;
  /** From 0. */
  line: number;
  text: string;
}

export interface Site {
  slug: string;
  title: string;
  audience: string;
  vault: Vault;
}
