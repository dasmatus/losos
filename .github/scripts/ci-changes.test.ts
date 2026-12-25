import { test, expect } from "bun:test";
import { join } from "node:path";

const script = join(import.meta.dir, "ci-changes.ts");

const lanes = [
  "rust",
  "tear",
  "wasm",
  "solana",
  "evm",
  "eval",
  "ctl",
  "ui",
  "tui",
  "images",
  "mail",
  "iso",
  "install",
  "discovery",
] as const;

async function runCiChanges(files: string[], args: string[] = []): Promise<Record<string, string>> {
  const proc = Bun.spawn(["bun", script, ...args], {
    stdin: "pipe",
    stdout: "pipe",
    stderr: "pipe",
  });
  proc.stdin.write(files.map((f) => `${f}\n`).join(""));
  proc.stdin.end();
  const [out, err] = await Promise.all([
    new Response(proc.stdout).text(),
    new Response(proc.stderr).text(),
  ]);
  const code = await proc.exited;
  if (code !== 0) throw new Error(`ci-changes.ts exited ${code}: ${err}`);
  const parsed: Record<string, string> = {};
  for (const line of out.split("\n")) {
    const eq = line.indexOf("=");
    if (eq <= 0) continue;
    parsed[line.slice(0, eq)] = line.slice(eq + 1);
  }
  return parsed;
}

test("a backend source change: rust, narrowed without --pr only", async () => {
  const plain = await runCiChanges(["backend/src/http.rs"]);
  expect(plain.rust).toBe("true");
  expect(plain.ctl).toBe("true");
  expect(plain.discovery).toBe("true");

  const pr = await runCiChanges(["backend/src/http.rs"], ["--pr"]);
  expect(pr.rust).toBe("true");
  expect(pr.ctl).toBe("false");
  expect(pr.discovery).toBe("false");
  expect(pr.iso).toBe("false");
  expect(pr.install).toBe("false");
  expect(pr.ui).toBe("false");
});

test("the GraphQL schema: rust, eval and the web UI, with --pr too", async () => {
  for (const args of [[], ["--pr"]]) {
    const out = await runCiChanges(["backend/graphql/box.graphql"], args);
    expect(out.full).toBe("false");
    for (const lane of ["rust", "eval", "ui"]) expect(out[lane]).toBe("true");
    const kept = await runCiChanges(["backend/graphql/kept.json"], args);
    for (const lane of ["rust", "eval"]) expect(kept[lane]).toBe("true");
  }
});

test("the schema of LosOS Repos: rust, eval and the web UI, with --pr too", async () => {
  for (const args of [[], ["--pr"]]) {
    const out = await runCiChanges(["backend/src/forge/graph/schema/repos.graphql"], args);
    expect(out.full).toBe("false");
    for (const lane of ["rust", "eval", "ui"]) expect(out[lane]).toBe("true");
    const door = await runCiChanges(["backend/src/forge/graph/door.rs"], args);
    expect(door.rust).toBe("true");
    expect(door.ui).toBe("false");
  }
});

test("the manage page's GraphQL schema turns the web UI on, with --pr too", async () => {
  for (const args of [[], ["--pr"]]) {
    const out = await runCiChanges(["edge/graph/graphql-manage/gateway.graphql"], args);
    expect(out.ui).toBe("true");
  }
});

test("the GraphQL crate: rust for its source, eval too for its manifest", async () => {
  const source = await runCiChanges(["backend/graph/src/schema.rs"], ["--pr"]);
  expect(source.rust).toBe("true");
  expect(source.eval).toBe("false");
  expect(source.ui).toBe("false");
  const manifest = await runCiChanges(["backend/graph/Cargo.toml"], ["--pr"]);
  for (const lane of ["rust", "eval"]) expect(manifest[lane]).toBe("true");
});

test("a sheets-core bump (tear's manifest) turns tear on", async () => {
  const out = await runCiChanges(["backend/tear/Cargo.toml"]);
  expect(out.tear).toBe("true");
});

test("the graph crates reach what is built with them", async () => {
  for (const file of ["edge/graph/graphql/box.graphql", "backend/graph/src/lib.rs"]) {
    const out = await runCiChanges([file]);
    for (const lane of ["rust", "ctl", "ui", "solana", "evm"]) expect(out[lane]).toBe("true");
    expect(out.tui).toBe("false");
    const pr = await runCiChanges([file], ["--pr"]);
    expect(pr.rust).toBe("true");
    expect(pr.ui).toBe("false");
  }
});

test("backend/Cargo.toml with --pr turns ctl on", async () => {
  const pr = await runCiChanges(["backend/Cargo.toml"], ["--pr"]);
  expect(pr.ctl).toBe("true");
});

test("the workspace's Cargo.lock runs every lane", async () => {
  const out = await runCiChanges(["Cargo.lock"], ["--pr"]);
  expect(out.full).toBe("true");
});

test("an ordinary UI source change with --pr: ui on", async () => {
  const pr = await runCiChanges(["admin-ui/app/src/x.ts"], ["--pr"]);
  expect(pr.ui).toBe("true");
});

test("--full turns every lane on", async () => {
  const out = await runCiChanges([], ["--full", "asked in test"]);
  expect(out.full).toBe("true");
  for (const lane of lanes) expect(out[lane]).toBe("true");
});

test("a change to ci.yml itself runs everything", async () => {
  const out = await runCiChanges([".github/workflows/ci.yml"]);
  expect(out.full).toBe("true");
  for (const lane of lanes) expect(out[lane]).toBe("true");
});

test("a docs-only change runs nothing", async () => {
  const out = await runCiChanges(["docs/ci-and-releases.md"], ["--pr"]);
  expect(out.full).toBe("false");
  for (const lane of lanes) expect(out[lane]).toBe("false");
});

test("a GraphQL schema is built into a service and into the pages' client", async () => {
  for (const folder of ["graphql", "graphql-cloud", "graphql-kb", "graphql-office"]) {
    for (const file of ["files.graphql", "kept.json"]) {
      const pr = await runCiChanges([`backend/${folder}/${file}`], ["--pr"]);
      expect(pr.rust).toBe("true");
      expect(pr.ui).toBe("true");
    }
  }
});

test("the client's generator: ui on", async () => {
  const pr = await runCiChanges(["admin-ui/app/scripts/graph/write.ts"], ["--pr"]);
  expect(pr.ui).toBe("true");
});
