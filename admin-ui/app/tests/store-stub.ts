// HTTP stand-in for the store API in browser checks.
//
// The live UI talks to the box. These routes are the same shapes, answered
// from the fixture catalogue plus the default skill repositories, so a
// check can prove the page issued the request without standing up lososd.

import type { Page, Route } from "playwright";
import { FIXTURE_CATALOGUE } from "../src/store/fixtures.ts";
import { defaultSkillItems } from "../src/store/skills-section.tsx";
import type { StoreInstalled, StoreItem, StoreKind, StoreShare } from "../src/store/types.ts";

export interface StoreStub {
  hits: string[];
}

const json = (route: Route, status: number, body: unknown) =>
  route.fulfill({ status, contentType: "application/json", body: JSON.stringify(body) });

function cloneInstalled(): StoreInstalled[] {
  return [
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
}

function ofKind(kind: StoreKind): StoreItem[] {
  return FIXTURE_CATALOGUE.filter((item) => item.kind === kind);
}

function findItem(id: string, extra: readonly StoreItem[]): StoreItem | null {
  return (
    extra.find((item) => item.id === id) ??
    FIXTURE_CATALOGUE.find((item) => item.id === id) ??
    configFromId(id)
  );
}

function configFromId(id: string): StoreItem | null {
  if (!(id.startsWith("tag-") || id.startsWith("config:") || id.includes(":"))) return null;
  const known: Record<string, string> = {
    "tag-assistant:loso": "Loso",
    "tag-skill:triage": "Triage",
    "tag-area:mail:inbox": "mail · inbox",
    "config-assistant-default": "Assistant starter",
  };
  const name = known[id] ?? id.split(":").at(-1) ?? id;
  return {
    id,
    kind: "config",
    name,
    summary: "A configuration from this box.",
    source: "This box",
    publisher: "LosOS",
    category: "config",
    installRef: id,
  };
}

function customSkill(source: string, subpath: string | undefined, ref: string | undefined): StoreItem {
  const leaf = subpath?.split("/").filter(Boolean).at(-1);
  const name = leaf !== undefined && leaf !== "" && !leaf.startsWith(".") ? leaf : source.split("/")[1] ?? source;
  const location = subpath !== undefined ? `${source}/${subpath}` : source;
  return {
    id: `skill-custom-${source.replace(/[^a-z0-9]+/g, "-")}-${name}`,
    kind: "skill",
    name,
    summary: `Skills from ${location}.`,
    source,
    publisher: source.split("/")[0] ?? source,
    category: "engineering",
    installRef: `git+https://github.com/${location}${ref !== undefined ? `#${ref}` : ""}`,
  };
}

function parseSources(raw: string): StoreItem[] {
  if (raw.trim() === "") return [];
  const extra: StoreItem[] = [];
  for (const part of raw.split(/[,\s]+/).filter(Boolean)) {
    const [body, ref] = part.split("#");
    if (body === undefined || body === "") continue;
    const bits = body.split("/");
    if (bits.length < 2) continue;
    const source = `${bits[0]}/${bits[1]}`;
    const subpath = bits.length > 2 ? bits.slice(2).join("/") : undefined;
    extra.push(customSkill(source, subpath, ref));
  }
  return extra;
}

// Register store routes after the catch-all so they win.
export async function stubStoreApi(page: Page): Promise<StoreStub> {
  const hits: string[] = [];
  let installed = cloneInstalled();
  let nextInstalled = installed.length + 1;
  const shares = new Map<string, StoreShare>();
  let nextShare = 1;
  const skills = defaultSkillItems();

  await page.route("**/api/store/**", async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    const method = request.method();
    const path = url.pathname;
    hits.push(`${method} ${path}`);

    if (method === "GET" && path === "/api/store/mcps") {
      const items = ofKind("mcp");
      return json(route, 200, { kind: "mcp", items, total: items.length });
    }
    if (method === "GET" && path === "/api/store/services") {
      const items = ofKind("service");
      return json(route, 200, { kind: "service", items, total: items.length });
    }
    if (method === "GET" && path === "/api/store/skills") {
      const extra = parseSources(url.searchParams.get("sources") ?? "");
      const items = [...skills, ...extra];
      return json(route, 200, { kind: "skill", items, total: items.length });
    }
    if (method === "GET" && path === "/api/store/installed") {
      return json(route, 200, { items: installed, total: installed.length });
    }
    if (method === "GET" && path === "/api/store/shares") {
      const list = [...shares.values()].reverse();
      return json(route, 200, { shares: list, total: list.length });
    }
    if (method === "GET" && path.startsWith("/api/store/share/")) {
      const token = decodeURIComponent(path.slice("/api/store/share/".length));
      const share = shares.get(token);
      if (share === undefined) return json(route, 404, { error: `no such share: ${token}` });
      return json(route, 200, share);
    }
    if (method === "POST" && path === "/api/store/install") {
      const body = request.postDataJSON() as {
        itemId?: string;
        target?: StoreInstalled["target"];
        assistantSlug?: string;
        values?: Record<string, unknown>;
      };
      const item = findItem(body.itemId ?? "", skills);
      if (item === null) return json(route, 400, { error: `no such store item: ${body.itemId}` });
      const record: StoreInstalled = {
        id: `installed-${nextInstalled++}`,
        itemId: item.id,
        kind: item.kind,
        name: item.name,
        source: item.source,
        publisher: item.publisher,
        installRef: item.installRef,
        target: body.target ?? "box",
        ...(body.assistantSlug !== undefined ? { assistantSlug: body.assistantSlug } : {}),
        ...(body.values !== undefined ? { values: body.values } : {}),
        installedAt: new Date().toISOString(),
      };
      installed = [
        ...installed.filter((entry) => entry.itemId !== item.id || entry.target !== record.target),
        record,
      ];
      return json(route, 200, record);
    }
    if (method === "DELETE" && path.startsWith("/api/store/installed/")) {
      const id = decodeURIComponent(path.slice("/api/store/installed/".length));
      const before = installed.length;
      installed = installed.filter((entry) => entry.id !== id);
      return json(route, 200, { id, deleted: installed.length < before });
    }
    if (method === "POST" && path === "/api/store/share") {
      const body = request.postDataJSON() as {
        itemId?: string;
        mode?: StoreShare["mode"];
        repoUrl?: string;
        expiresAt?: string | null;
      };
      const item = findItem(body.itemId ?? "", skills);
      if (item === null) return json(route, 400, { error: `no such store item: ${body.itemId}` });
      const token = `share-${nextShare++}`;
      const signature = body.mode === "link" ? `sig-${token}` : null;
      const share: StoreShare = {
        token,
        mode: body.mode ?? "repos",
        item,
        url: body.mode === "link" ? `/api/store/share/${token}#${signature ?? ""}` : null,
        repoUrl: body.mode === "repos" ? (body.repoUrl ?? null) : null,
        signature,
        createdAt: new Date().toISOString(),
        expiresAt: body.expiresAt ?? null,
      };
      shares.set(token, share);
      return json(route, 200, share);
    }
    if (method === "DELETE" && path.startsWith("/api/store/share/")) {
      const token = decodeURIComponent(path.slice("/api/store/share/".length));
      const existed = shares.delete(token);
      return json(route, existed ? 200 : 404, existed ? { deleted: true } : { error: `no such share: ${token}` });
    }
    return json(route, 404, { error: `no stub for ${method} ${path}` });
  });

  return { hits };
}
