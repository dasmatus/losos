/* Made by scripts/graph.ts from backend/src/forge/graph/schema/wiki.graphql: change that. */

export interface Wikis {
  wikis: WikiSpace[];
  hits: WikiHit[];
}

export interface WikiSpace {
  owner: string;
  repo: string;
  full_name: string;
  description: string;
  visibility: string;
  writable: boolean;
  pages: number;
  home: string | null;
  updated: WikiChange | null;
  html_url: string;
}

export interface WikiHits {
  hits: WikiHit[];
}

export interface WikiHit {
  owner: string;
  repo: string;
  page: string;
  title: string;
  line: number | null;
  text: string | null;
  html_url: string;
}

export interface Wiki {
  /** Whether anyone wrote a page yet. */
  exists: boolean;
  writable: boolean;
  clone_url: string;
  branch: string;
  /** The page the wiki opens on. */
  home: string | null;
  updated: WikiChange | null;
  pages: WikiEntry[];
}

export interface WikiEntry {
  name: string;
  title: string;
  path: string;
  size: number;
}

export interface WikiChange {
  sha: string;
  date: string;
  author: string;
  subject: string;
}

export interface WikiPage {
  name: string;
  title: string;
  path: string;
  /** The version read, which a save hands back. */
  sha: string;
  commit: string;
  text: string;
  updated: WikiChange | null;
  /** Its changes, newest first. */
  history: WikiChange[];
  /** The sidebar and the footer around it, and the pages they are. */
  sidebar: string | null;
  sidebar_page: string | null;
  footer: string | null;
  footer_page: string | null;
}

export interface WikiPageInput {
  text: string;
  /** The version the change starts from; none for a new page. */
  sha?: string | null;
  message?: string | null;
}
