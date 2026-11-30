/* Fixture data for the app-store foundation (api.ts), and the filter that
 * keeps LosOS's own already-implemented MCP tools out of external catalogs.
 *
 * Everything here is small and realistic but invented; nothing is fetched.
 * api.ts's one transport boundary answers from this module; a later phase
 * swaps that boundary for real HTTP against the same shapes (types.ts).
 */

import type {
  StoreInstallRequest,
  StoreInstalled,
  StoreItem,
  StoreKind,
  StoreList,
  StoreShare,
  StoreShareRequest,
  StoreTransportRequest,
} from "./types";

// ── Tools LosOS already implements, to exclude from external catalogs ──────

/* The 19 tools of backend/src/bin/losos-mcp.rs (losos-mcp, the box's own
 * MCP server). An external catalog entry with one of these names would
 * duplicate a tool the box already has, so filtered catalogs drop it. */
export const LOSOS_MCP_TOOL_NAMES = [
  "box_status",
  "me",
  "cloud_search",
  "cloud_files",
  "git_repos",
  "git_text",
  "mail_mailboxes",
  "mail_search",
  "tag_view",
  "tag_ask",
  "statistics",
  "apps_list",
  "logs_recent",
  "problems_list",
  "tag_area",
  "tag_assistant",
  "tag_skill",
  "tag_clearance",
  "tag_stop",
] as const;

/* The 10 companion tools of admin-ui/tui/src/agents/mcp.rs (the TUI's own
 * MCP server for its agent). Same rule: already implemented, never offered
 * from an external catalog. `box_status` and `mail_search` appear in both
 * lists; EXCLUDED_MCP_TOOL_NAMES holds the union. */
export const COMPANION_MCP_TOOL_NAMES = [
  "whoami",
  "box_status",
  "cloud_list_folder",
  "cloud_find_files",
  "cloud_search_text",
  "git_list_repositories",
  "git_search_code",
  "mail_list_folders",
  "mail_search",
  "mail_read",
] as const;

/** Every tool name LosOS already implements, union of both servers. */
export const EXCLUDED_MCP_TOOL_NAMES: readonly string[] = [
  ...new Set<string>([...LOSOS_MCP_TOOL_NAMES, ...COMPANION_MCP_TOOL_NAMES]),
];

/** Whether `name` is a tool LosOS already implements. */
export function isExcludedMcpToolName(name: string): boolean {
  return EXCLUDED_MCP_TOOL_NAMES.includes(name);
}

/** Drop entries whose name is a tool LosOS already implements. */
export function excludeImplementedMcpTools<T extends { name: string }>(items: readonly T[]): T[] {
  return items.filter((item) => !isExcludedMcpToolName(item.name));
}

// ── Local or self-hosted MCPs only ──────────────────────────────────────────
//
// Mirrors backend/src/store.rs's `is_local_mcp`. A catalogue cannot prove
// that the owner of a public host controls it, so only loopback and private
// addresses count as self-hosted. Hosted SaaS endpoints and cloud-only rows
// are dropped, including a local wrapper that reaches one.

const LOCAL_PACKAGE_PREFIXES = [
  "npm:", "pypi:", "pip:", "cargo:", "docker:", "podman:", "local:",
] as const;

const LOCAL_RUNNERS = new Set([
  "npx", "npm", "pnpm", "yarn", "bunx", "bun", "pipx", "pip", "python", "python3",
  "uvx", "uv", "cargo", "docker", "podman", "node",
]);

function isLocalHost(rawHost: string): boolean {
  const h = rawHost.toLowerCase().replace(/^\[|\]$/g, "").replace(/\.$/, "");
  if (h === "localhost" || h === "ip6-localhost" || h.endsWith(".localhost") || h.endsWith(".local")) {
    return true;
  }
  const parts = h.split(".");
  if (parts.length === 4 && parts.every((p) => /^\d{1,3}$/.test(p))) {
    const a = Number(parts[0]);
    const b = Number(parts[1]);
    if (a === 127 || a === 10 || (a === 172 && b >= 16 && b <= 31) || (a === 192 && b === 168) || (a === 169 && b === 254)) {
      return true;
    }
  }
  if (h === "::1" || /^f[cd][0-9a-f]*:/.test(h) || /^fe[89ab][0-9a-f]*:/.test(h)) {
    return true;
  }
  return false;
}

function hasPublicEndpoint(raw: string): boolean {
  return raw.split(/\s+/).some((token) => {
    const t = token.replace(/^["'(),;]+|["'(),;]+$/g, "");
    try {
      const u = new URL(t);
      return (u.protocol === "http:" || u.protocol === "https:") && !isLocalHost(u.hostname);
    } catch {
      return false;
    }
  });
}

/** Whether one MCP entry installs on this box or on a self-hosted endpoint. */
export function isLocalMcp<T extends { installRef?: string }>(item: T): boolean {
  const raw = (item.installRef ?? "").trim();
  if (!raw || hasPublicEndpoint(raw)) return false;
  const lower = raw.toLowerCase();
  if (LOCAL_PACKAGE_PREFIXES.some((p) => lower.startsWith(p) && raw.length > p.length)) return true;
  if (lower.startsWith("http://") || lower.startsWith("https://")) {
    try {
      return isLocalHost(new URL(raw).hostname);
    } catch {
      return false;
    }
  }
  return LOCAL_RUNNERS.has(raw.split(/\s+/)[0]?.toLowerCase() ?? "");
}

/** Drop hosted/cloud-only MCP entries; other store kinds are unaffected. */
export function onlyLocalMcps<T extends { kind: string; installRef?: string }>(items: readonly T[]): T[] {
  return items.filter((item) => item.kind !== "mcp" || isLocalMcp(item));
}

// ── Small realistic fixtures ───────────────────────────────────────────────

const FIXTURE_MCPS: readonly StoreItem[] = [
  {
    id: "mcp-filesystem",
    kind: "mcp",
    name: "filesystem",
    summary: "Read and write files under a folder you choose.",
    source: "modelcontextprotocol/servers",
    publisher: "Model Context Protocol",
    verified: true,
    category: "files",
    installRef: "npm:@modelcontextprotocol/server-filesystem",
  },
  {
    id: "mcp-github",
    kind: "mcp",
    name: "github",
    summary: "Search repositories, read issues and open pull requests.",
    source: "modelcontextprotocol/servers",
    publisher: "Model Context Protocol",
    verified: true,
    category: "development",
    installRef: "npm:@modelcontextprotocol/server-github",
  },
  {
    id: "mcp-memory",
    kind: "mcp",
    name: "memory",
    summary: "A small knowledge graph the assistant keeps between sessions.",
    source: "modelcontextprotocol/servers",
    publisher: "Model Context Protocol",
    verified: true,
    category: "memory",
    installRef: "npm:@modelcontextprotocol/server-memory",
  },
  /* Hosted stand-in: filtered out below, so it must never reach the UI. */
  {
    id: "mcp-hosted-linear",
    kind: "mcp",
    name: "linear",
    summary: "A hosted SaaS endpoint, listed here only to prove it is dropped.",
    source: "OpenChamber integrations",
    publisher: "Linear",
    verified: true,
    category: "development",
    installRef: "https://mcp.linear.app/mcp",
  },
];

const FIXTURE_SERVICES: readonly StoreItem[] = [
  {
    id: "service-jellyfin",
    kind: "service",
    name: "Jellyfin",
    summary: "Stream your own movies and music.",
    source: "Docker Hub",
    publisher: "jellyfin",
    verified: false,
    category: "media",
    installRef: "jellyfin/jellyfin:latest",
    iconUrl: "https://raw.githubusercontent.com/jellyfin/jellyfin-web/master/src/assets/img/banner-light.png",
  },
  {
    id: "service-nextcloud",
    kind: "service",
    name: "Nextcloud",
    summary: "Files, calendars and contacts on your own server.",
    source: "Docker Hub",
    publisher: "nextcloud",
    verified: false,
    category: "files",
    installRef: "nextcloud:latest",
  },
  {
    id: "service-home-assistant",
    kind: "service",
    name: "Home Assistant",
    summary: "Automate lights, sensors and appliances at home.",
    source: "Docker Hub",
    publisher: "homeassistant",
    verified: false,
    category: "automation",
    installRef: "ghcr.io/home-assistant/home-assistant:stable",
  },
];

const FIXTURE_SKILLS: readonly StoreItem[] = [
  {
    id: "skill-release-notes",
    kind: "skill",
    name: "release-notes",
    summary: "Turn merged changes into a readable changelog entry.",
    source: "LosOS",
    publisher: "LosOS",
    verified: true,
    category: "writing",
    installRef: "skills/release-notes",
  },
  {
    id: "skill-meeting-summary",
    kind: "skill",
    name: "meeting-summary",
    summary: "Summarize a meeting transcript into decisions and owners.",
    source: "community",
    publisher: "example-org",
    verified: false,
    category: "productivity",
    installRef: "git+https://example.org/skills/meeting-summary",
  },
];

const FIXTURE_CONFIGS: readonly StoreItem[] = [
  {
    id: "config-assistant-default",
    kind: "config",
    name: "Assistant starter",
    summary: "A shared assistant configuration: name, prompt, clearance and skills.",
    source: "shared",
    publisher: "example-org",
    verified: false,
    category: "assistant",
    installRef: "configs/assistant-starter",
  },
];

/** The raw fixture catalog, before filtering. */
export const FIXTURE_STORE_ITEMS: readonly StoreItem[] = [
  ...FIXTURE_MCPS,
  ...FIXTURE_SERVICES,
  ...FIXTURE_SKILLS,
  ...FIXTURE_CONFIGS,
];

/** The filtered fixture catalog: hosted/cloud-only MCPs and implemented tool names removed. */
export const FIXTURE_CATALOGUE: readonly StoreItem[] = excludeImplementedMcpTools(
  onlyLocalMcps(FIXTURE_STORE_ITEMS),
);

const FIXTURE_INSTALLED: readonly StoreInstalled[] = [
  {
    id: "installed-1",
    itemId: "mcp-filesystem",
    kind: "mcp",
    name: "filesystem",
    source: "modelcontextprotocol/servers",
    publisher: "Model Context Protocol",
    installRef: "npm:@modelcontextprotocol/server-filesystem",
    target: "assistant",
    assistantSlug: "loso",
    installedAt: "2026-01-04T10:15:00.000Z",
  },
  {
    id: "installed-2",
    itemId: "service-jellyfin",
    kind: "service",
    name: "Jellyfin",
    source: "Docker Hub",
    publisher: "jellyfin",
    installRef: "jellyfin/jellyfin:latest",
    target: "box",
    installedAt: "2026-01-02T08:00:00.000Z",
  },
];

// ── Fixture transport state ────────────────────────────────────────────────
//
// The boundary answers from these in-memory lists; installs, removals and
// shares mutate them so a later phase swapping real HTTP sees the same
// contract. Nothing here persists.

let installedItems: StoreInstalled[] = FIXTURE_INSTALLED.map((item) => ({ ...item }));
const createdShares = new Map<string, StoreShare>();
let nextInstalledId = FIXTURE_INSTALLED.length + 1;
let nextShareId = 1;

function listForKind(kind: StoreKind): StoreList {
  const items = FIXTURE_CATALOGUE.filter((item) => item.kind === kind);
  return { kind, items, total: items.length };
}

function findCatalogItem(itemId: string): StoreItem | null {
  return FIXTURE_CATALOGUE.find((item) => item.id === itemId) ?? null;
}

/* Answer one store request from fixtures. Called by api.ts's transport
 * boundary; a later phase replaces that boundary's body with real HTTP and
 * this stays unused. */
export function answerFixtureRequest(request: StoreTransportRequest): unknown {
  const { method, path, body } = request;

  if (method === "GET") {
    if (path === "/api/store/mcps") return listForKind("mcp");
    if (path === "/api/store/services") return listForKind("service");
    if (path === "/api/store/skills") return listForKind("skill");
    if (path === "/api/store/installed") return { items: installedItems, total: installedItems.length };
    if (path.startsWith("/api/store/share/")) {
      const token = decodeURIComponent(path.slice("/api/store/share/".length));
      const share = createdShares.get(token);
      if (share === undefined) throw new Error(`no such share: ${token}`);
      return share;
    }
  }

  if (method === "POST" && path === "/api/store/install") {
    const req = body as StoreInstallRequest;
    const item = findCatalogItem(req.itemId);
    if (item === null) throw new Error(`no such store item: ${req.itemId}`);
    const record: StoreInstalled = {
      id: `installed-${nextInstalledId++}`,
      itemId: item.id,
      kind: item.kind,
      name: item.name,
      source: item.source,
      publisher: item.publisher,
      installRef: item.installRef,
      target: req.target,
      ...(req.assistantSlug !== undefined ? { assistantSlug: req.assistantSlug } : {}),
      ...(req.values !== undefined ? { values: req.values } : {}),
      installedAt: new Date().toISOString(),
    };
    installedItems = [...installedItems.filter((i) => i.itemId !== item.id || i.target !== req.target), record];
    return record;
  }

  if (method === "DELETE" && path.startsWith("/api/store/installed/")) {
    const id = decodeURIComponent(path.slice("/api/store/installed/".length));
    const before = installedItems.length;
    installedItems = installedItems.filter((item) => item.id !== id);
    return { id, deleted: installedItems.length < before };
  }

  if (method === "POST" && path === "/api/store/share") {
    const req = body as StoreShareRequest;
    const item = findCatalogItem(req.itemId);
    if (item === null) throw new Error(`no such store item: ${req.itemId}`);
    const token = `share-${nextShareId++}`;
    const signature = req.mode === "link" ? `sig-${token}` : null;
    const share: StoreShare = {
      token,
      mode: req.mode,
      item,
      url: req.mode === "link" ? `https://store.local/share/${token}#${signature ?? ""}` : null,
      repoUrl: req.mode === "git" ? (req.repoUrl ?? null) : null,
      signature,
      createdAt: new Date().toISOString(),
      expiresAt: req.expiresAt ?? null,
    };
    createdShares.set(token, share);
    return share;
  }

  throw new Error(`no fixture for ${method} ${path}`);
}
