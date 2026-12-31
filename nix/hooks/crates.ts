// The crates.json manifest: which crates are linted, and which ones a set
// of changed files reaches, its path dependents included.

import { existsSync, readdirSync, readFileSync } from "node:fs";
import * as path from "node:path";
import { hookRoot } from "./state.ts";

// crates.json lists the workspace's crates and the gates on each
// (nix/check-crates.ts holds it to the workspace; devenv.nix reads it too).
// A path ending in /* is every child directory with a Cargo.toml. Read
// lazily: pre-push re-points hookRoot at a temporary worktree.
type Crate = { path: string; fmt: boolean; test: boolean };

function expandCrate(c: Crate): Crate[] {
  if (!c.path.endsWith("/*")) return [c];
  const parent = c.path.slice(0, -2);
  return readdirSync(path.join(hookRoot(), parent), { withFileTypes: true })
    .filter((e) => e.isDirectory() && existsSync(path.join(hookRoot(), parent, e.name, "Cargo.toml")))
    .map((e) => ({ ...c, path: `${parent}/${e.name}` }))
    .sort((a, b) => a.path.localeCompare(b.path));
}

function crateManifest(): Crate[] {
  return (JSON.parse(readFileSync(path.join(hookRoot(), "crates.json"), "utf8")) as {
    crates: Crate[];
  }).crates.flatMap(expandCrate);
}

/** Every linted crate, as devenv.nix's `linted` and CI's clippy job list them. */
export function hookCrates(): string[] {
  return crateManifest()
    .filter((c) => c.fmt)
    .map((c) => c.path);
}

/** The crates a set of changed files reaches, its dependents included: a crate
 *  that depends on another by path is linted and tested with it, as CI does
 *  by running every crate. */
export function hookCratesFor(files: string): string[] {
  const want = new Set<string>();
  for (const f of files.split("\n").filter(Boolean)) {
    for (const c of hookCrates()) {
      if (f.startsWith(`${c}/`)) want.add(c);
    }
    if (f.startsWith("backend/access/") || f.startsWith("backend/access-core/")) {
      want.add("backend/access");
      want.add("backend");
      want.add("edge/registrar");
      want.add("edge/vercel");
      want.add("admin-ui/tui");
    }
    if (f.startsWith("backend/installer-core/") || f.startsWith("backend/state-core/")) want.add("backend");
    if (/^backend\/(admission|agents|edge|host|market|mcp|mesh|owner|wire)-core\//.test(f)) want.add("backend");
    if (/^backend\/agents(-core\/|\.json$)/.test(f)) want.add("backend/mcp-core"); // it takes the tool catalogue from there
    if (f.startsWith("backend/state-core/")) for (const c of ["edge", "market", "mesh"]) want.add(`backend/${c}-core`);
    if (/^backend\/(agents|schema|sections)\.json$/.test(f)) want.add("backend/agents-core"); // its tests read them
    if (f.startsWith("backend/states/")) {
      want.add("backend/ci-core");
      for (const p of ["assistant", "basic", "problems"]) want.add(`backend/plugins/${p}`);
    }
    if (f.startsWith("backend/jobs/") || f.startsWith("backend/states/")) {
      for (const c of ["backend", "edge/registrar", "edge/vercel"]) want.add(c);
    }
    if (/^backend\/(states|visibility|plugins\/widget)\//.test(f)) want.add("backend/ai-core");
    if (/^backend\/(states|visibility)\//.test(f)) want.add("backend/forge-core");
    if (f.startsWith("backend/plugins/ai-guard/")) for (const c of ["ai-core", "forge-core", "plugins/assistant"]) want.add(`backend/${c}`);
    if (f.startsWith("backend/states/")) for (const c of ["apps", "docker", "state"]) want.add(`backend/${c}-core`);
    // The edge's schema, which the registrar serves and lososd asks, and the
    // crate it is served with.
    if (f.startsWith("backend/graph/")) want.add("edge/graph");
    if (f.startsWith("backend/graph/") || f.startsWith("edge/graph/")) {
      for (const c of ["backend", "edge/registrar", "edge/vercel"]) want.add(c);
    }
    // losos asks the box questions its tests check against the box's schema.
    if (f.startsWith("backend/graphql/") || f.startsWith("backend/graph/")) want.add("admin-ui/tui");
    if (f.startsWith("backend/machine-core/")) want.add("backend/machine");
    if (f.startsWith("backend/t3-core/")) for (const c of ["backend/t3-agent", "edge/registrar", "edge/vercel"]) want.add(c);
    if (f.startsWith("backend/people-core/") || f === "backend/sections.json") for (const c of ["backend/people-core", "backend/sign-in-core", "backend"]) want.add(c);
    if (f.startsWith("backend/sign-in-core/")) want.add("backend");
    if (f.startsWith("backend/convert/")) want.add("backend/cloud-core");
    if (f.startsWith("backend/volumes-core/")) want.add("backend/volumes");
    if (["hivemind", "hivemind-server-core", "volumes", "volumes-core"].some((c) => f.startsWith(`backend/${c}/`))) {
      want.add("backend/hivemind-server");
    }
    if (f.startsWith("backend/plugins/") || f.startsWith("backend/db/")) want.add("backend");
    if (f.startsWith("backend/plugins/names/")) want.add("backend/apps-core");
    if (f.startsWith("backend/plugins/names/") || f.startsWith("backend/apps-core/")) want.add("backend/store-core");
    if (f === "Cargo.toml" || f === "Cargo.lock" || f.startsWith("backend/fields/")) for (const c of hookCrates()) want.add(c); // every crate reads them
    if (f.startsWith("edge/registrar/")) want.add("edge/vercel");
    // Its end-to-end test runs the registrar's own door.
    if (f.startsWith("edge/registrar/src/t3code/")) want.add("backend/t3-agent");
    // speedrun's two crates keep no tests of their own: speedrun-tests has them.
    if (
      f.startsWith("tools/speedrun/speedrun/") ||
      f.startsWith("tools/speedrun/speedrun-core/")
    ) {
      want.add("tools/speedrun/speedrun-tests");
    }
    if (f === "modules/overrides.nix") for (const c of ["backend", "backend/state-core"]) want.add(c);
    if (f.startsWith("nix/tests/cloud-old-tables/")) want.add("backend");
    if (
      f.startsWith("admin-ui/app/src/i18n/") ||
      f === "admin-ui/app/src/styles/tokens.css" ||
      f === "admin-ui/app/src/screens/settings/panes.ts" ||
      f === "admin-ui/themes/brand/salmon-128.png"
    ) {
      want.add("admin-ui/tui");
    }
  }
  // The backend crate's path dependencies live inside it.
  if (want.has("backend/access")) want.add("backend");
  return hookCrates().filter((c) => want.has(c));
}
