/* Made by scripts/graph.ts from backend/graphql/store.graphql: change that. */

export interface StoreList {
  /** Which catalog this list is from; absent on a merged list. */
  kind: string | null;
  items: StoreItem[];
  /** Total matches before paging; items.length when nothing pages. */
  total: number;
  /** More sources are still being read in the background: ask again. */
  refreshing: boolean;
  /** The sources that did not load, by name. */
  unread: string[];
  /** On the MCP list: the connection gate add-ons need. */
  gate: StoreGate | null;
  /** On the services list: the accounts a service may run as now. */
  runAs: string[] | null;
}

export interface StoreItem {
  /** Stable id inside its source catalog. */
  id: string;
  kind: string;
  name: string;
  /** One or two sentences on what it is and does. */
  summary: string;
  /** Which catalog or registry it comes from (shown verbatim, never abbreviated). */
  source: string;
  /** Who published it. */
  publisher: string;
  /** Who wrote it: their account on the forge with the source code. Services only. */
  author: string | null;
  /** The address of that account. */
  authorUrl: string | null;
  /** True when the source has checked it; absent or false when nobody has. */
  verified: boolean | null;
  /** Free-form grouping ('productivity', 'databases', …), when the source has one. */
  category: string | null;
  /** What installing needs: a package reference, repo URL, image reference, … Passed back in StoreInstallRequest.itemId context to the backend. */
  installRef: string;
  /** Icon to show, when the source has one. */
  iconUrl: string | null;
}

export interface StoreGate {
  open: boolean;
  /** 'primary' | 'secondary' | 'tertiary', when the box has an edge. */
  tier: string | null;
  /** 'noEdge' | 'secondaryPath' | 'unknownTier', when closed. */
  reason: string | null;
  /** The box's own sentence, when closed. */
  message: string | null;
}

export interface StoreInstalledList {
  items: StoreInstalled[];
  total: number;
}

export interface StoreInstalled {
  /** Prefixed ins-; this is what storeUninstall takes. */
  id: string;
  itemId: string;
  kind: string;
  name: string;
  source: string;
  publisher: string;
  installRef: string;
  target: string;
  assistantSlug: string | null;
  /** The settings it was given; only in the answer to storeInstall. */
  values: unknown;
  /** ISO-8601, UTC. */
  installedAt: string;
  cloudUser: string | null;
  /** A template's copy in LosOS Cloud; only in the answer to storeInstall. */
  cloudPath: string | null;
  /** Whether a copy was there already and was kept; only in the answer to storeInstall. */
  keptExisting: boolean | null;
  runAs: string | null;
  /** How it is started: npm, pip, cargo, oci or dockerhub; absent on what runs nothing. */
  runtime: string | null;
  /** The package or image the runtime takes. */
  package: string | null;
  /** The program and its arguments, when the package's own default is not used. */
  command: string[] | null;
}

export interface StoreInstallInput {
  itemId: string;
  /** assistant or box. */
  target: string;
  /** Required when target is assistant. */
  assistantSlug?: string | null;
  /** At most 16 KiB. */
  values?: unknown;
  /** A service's account; notshared when left out. */
  runAs?: string | null;
}

export interface StoreRemoval {
  id: string;
  deleted: boolean;
}

export interface StoreShare {
  token: string;
  mode: string;
  item: StoreItem;
  url: string | null;
  repoUrl: string | null;
  signature: string | null;
  createdAt: string;
  expiresAt: string | null;
}

export interface StoreShareInput {
  itemId: string;
  /** repos or link. */
  mode: string;
  /** Needed with repos, refused with link. */
  repoUrl?: string | null;
  values?: unknown;
  /** RFC 3339, or null for never. */
  expiresAt?: string | null;
}

export interface StoreShareList {
  shares: StoreShare[];
  total: number;
}
