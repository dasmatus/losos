/* The app-store foundation shared by the four catalog sections
 * (mcps-section.tsx, services-section.tsx, skills-section.tsx,
 * sharing-section.tsx) and the typed client (api.ts).
 *
 * Vocabulary rule from the Apps pane (screens/settings/pane-apps.tsx) and
 * lib/apps.ts: nothing user-facing names a container runtime, an
 * orchestrator or any of their nouns. A service is a service; how it is
 * packaged is this system's problem, not the reader's.
 */

/* Typed i18n key (lib/i18n). Type-only; the catalogue in i18n/ holds en/sk/de. */
import type { MessageKey } from "@/lib/i18n";

// ── Catalog items ──────────────────────────────────────────────────────────

/** What kind of thing a store entry is. */
export type StoreKind =
  /** An MCP server added to an assistant. */
  | "mcp"
  /** A service added to this system. */
  | "service"
  /** A skill: instructions an assistant carries. */
  | "skill"
  /** A shared configuration (Tag/Assistant config sharing). */
  | "config";

/** One entry in a catalog. */
export interface StoreItem {
  /** Stable id inside its source catalog. */
  id: string;
  kind: StoreKind;
  name: string;
  /** One or two sentences on what it is and does. */
  summary: string;
  /** Which catalog or registry it comes from (shown verbatim, never abbreviated). */
  source: string;
  /** Who published it. */
  publisher: string;
  /** True when the source has checked it; absent or false when nobody has. */
  verified?: boolean;
  /** Free-form grouping ("productivity", "databases", …), when the source has one. */
  category?: string;
  /** What installing needs: a package reference, repo URL, image reference, …
   *  Passed back in StoreInstallRequest.itemId context to the backend. */
  installRef: string;
  /** Icon to show, when the source has one. */
  iconUrl?: string;
}

// ── Lists ──────────────────────────────────────────────────────────────────

/** Whether add-ons may be installed and run now: they need a connection to
 *  an official edge (primary or tertiary). Browsing is open either way. */
export interface StoreGate {
  open: boolean;
  /** "primary" | "secondary" | "tertiary", when the box has an edge. */
  tier?: string;
  /** "noEdge" | "secondaryPath" | "unknownTier", when closed. */
  reason?: string;
  /** The box's own sentence, when closed. */
  message?: string;
}

/** A list answer from GET /api/store/{mcps,services,skills}. */
export interface StoreList {
  /** Which catalog this list is from; absent on a merged list. */
  kind?: StoreKind;
  items: StoreItem[];
  /** Total matches before paging; items.length when nothing pages. */
  total: number;
  /** On the MCP list: the connection gate add-ons need. */
  gate?: StoreGate;
}

// ── Installing ─────────────────────────────────────────────────────────────

/** Where an install lands. */
export type StoreInstallTarget =
  /** Added to one assistant; assistantSlug names which. */
  | "assistant"
  /** Added to this system as a whole. */
  | "box";

/** POST /api/store/install. */
export interface StoreInstallRequest {
  /** StoreItem.id of the catalog entry. */
  itemId: string;
  target: StoreInstallTarget;
  /** Required when target is "assistant". */
  assistantSlug?: string;
  /** Values for the item's own settings; keys are the item's schema, values unknown. */
  values?: Record<string, unknown>;
}

// ── Installed ──────────────────────────────────────────────────────────────

/** One installed entry; `id` is what DELETE /api/store/installed/{id} takes. */
export interface StoreInstalled {
  /** Installation record id (not StoreItem.id). */
  id: string;
  /** StoreItem.id it was installed from. */
  itemId: string;
  kind: StoreKind;
  name: string;
  /** Which catalog it came from. */
  source: string;
  publisher: string;
  installRef: string;
  target: StoreInstallTarget;
  /** Which assistant, when target is "assistant". */
  assistantSlug?: string;
  /** Values it was installed with. */
  values?: Record<string, unknown>;
  /** ISO-8601 time it was installed. */
  installedAt: string;
  /** How the box runs it ("npm", "pip", "cargo", "oci", "dockerhub"). */
  runtime?: string;
  /** The package or image the runtime takes. */
  package?: string;
  /** The program and its arguments, when not the package's default. */
  command?: string[];
}

/** Answer from GET /api/store/installed. */
export interface StoreInstalledList {
  items: StoreInstalled[];
  total: number;
}

/** Answer from DELETE /api/store/installed/{id}. */
export interface StoreRemoval {
  id: string;
  deleted: boolean;
}

// ── Sharing ────────────────────────────────────────────────────────────────

/** How a shared config travels. */
export type StoreShareMode =
  /** Pushed to / readable from a private LosOS Repos repository. */
  | "repos"
  /** A signed link anyone holding it can read. */
  | "link";

/** POST /api/store/share. */
export interface StoreShareRequest {
  /** StoreItem.id to share; for kind "config" entries, the config to share. */
  itemId: string;
  mode: StoreShareMode;
  /** Private Git repository to share through, when mode is "git". */
  repoUrl?: string;
  /** Secrets/values that must not travel in a signed link; mode "link" rejects them. */
  values?: Record<string, unknown>;
  /** ISO-8601 expiry for signed links; null never expires. */
  expiresAt?: string | null;
}

/** Answer from GET /api/store/shares. */
export interface StoreShareList {
  shares: StoreShare[];
  total: number;
}

/** A share, as POST /api/store/share answers and GET /api/store/share/{token} reads. */
export interface StoreShare {
  /** Opaque token; GET /api/store/share/{token} reads it back. */
  token: string;
  mode: StoreShareMode;
  /** The shared catalog entry. */
  item: StoreItem;
  /** Signed link to hand over, when mode is "link"; null otherwise. */
  url: string | null;
  /** Private Git repository it was shared through, when mode is "git"; null otherwise. */
  repoUrl: string | null;
  /** Signature over the shared content, when mode is "link". */
  signature: string | null;
  /** ISO-8601 time it was created. */
  createdAt: string;
  /** ISO-8601 expiry, or null. */
  expiresAt: string | null;
}

// ── Transport ──────────────────────────────────────────────────────────────

/** One request to the store backend, independent of how it is carried. */
export interface StoreTransportRequest {
  method: "GET" | "POST" | "DELETE";
  /** API path, e.g. /api/store/mcps. */
  path: string;
  /** JSON body for POST. */
  body?: unknown;
}

// ── Sections on the Apps pane ──────────────────────────────────────────────

/** Scope of a store section: what a person needs to reach it. */
export type StoreSectionScope =
  /** Whole-system administration; needs an administrator. */
  | "system"
  /** Per-person; anyone signed in with access to the Apps pane. */
  | "user";

/** Which store section this is. */
export type StoreSectionId = "mcps" | "services" | "skills" | "sharing";

/** Metadata for one section wired into the Apps pane. */
export interface StoreSectionMeta {
  id: StoreSectionId;
  /** Explicit scope marker; later work enforces it. */
  scope: StoreSectionScope;
  /** Kind of catalog entries the section shows, when it lists any. */
  kind?: StoreKind;
  /** Section name in backend/sections.json passed to canUse(). */
  section: string;
  /** i18n key for the section's title. */
  titleKey: MessageKey;
  /** Stable data-testid on the section element. */
  testId: string;
}

/** Props every store section component takes (the stubs and what replaces them). */
export interface StoreSectionProps {
  /** Whether to load anything yet: false while nobody is signed in or locked. */
  active: boolean;
  /** Whether controls inside are disabled (the Apps pane passes
   *  form.locked || !form.ready; locks are never weakened). */
  disabled: boolean;
}
