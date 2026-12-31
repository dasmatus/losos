import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { expect, test } from "bun:test";
import { CrateVersion } from "./crate-version.ts";
import { ReleaseTree } from "./release-tree.ts";

const root = '[workspace]\nmembers = ["a"]\n\n[workspace.package]\nedition = "2021"\nversion = "0.8.0"\n\n[workspace.dependencies]\nserde = { version = "1" }\n';
const member = '[package]\nname = "losos-a"\nversion.workspace = true\n\n[[bin]]\nname = "a"\n';
const app = '{\n  "productName": "LosOS",\n  "version": "0.8.0"\n}\n';
const lock = [
  "version = 4\n",
  '[[package]]\nname = "losos-a"\nversion = "0.8.0"\ndependencies = [\n "serde",\n]\n',
  '[[package]]\nname = "losos-mdx"\nversion = "0.8.0"\nsource = "git+https://example.com/common#abc"\n',
  '[[package]]\nname = "serde"\nversion = "0.8.0"\nsource = "registry+https://example.com"\n',
].join("\n");

async function checkout(files: Record<string, string>): Promise<string> {
  const top = await mkdtemp(`${tmpdir()}/release-tree-`);
  for (const [path, text] of Object.entries(files)) await Bun.write(`${top}/${path}`, text);
  await Bun.$`git init -q && git add .`.cwd(top).quiet();
  return top;
}

test("a tag is three numbers to Cargo", () => {
  expect(CrateVersion.fromTag("v0.9.0")).toBe("0.9.0");
  expect(CrateVersion.fromTag("v1")).toBe("1.0.0");
  expect(CrateVersion.fromTag("v0.1.4.1")).toBe("0.1.4");
});

test("only the workspace's own version line moves", () => {
  expect(CrateVersion.ofWorkspace(root)).toBe("0.8.0");
  expect(CrateVersion.inManifest(root, "0.9.0")).toBe(root.replace('"0.8.0"', '"0.9.0"'));
  const windows = root.replaceAll("\n", "\r\n");
  expect(CrateVersion.inManifest(windows, "0.9.0")).toBe(windows.replace('"0.8.0"', '"0.9.0"'));
});

test("a member inherits, and its name is the package's", () => {
  expect(CrateVersion.inherits(member)).toBe(true);
  expect(CrateVersion.inherits(member.replace("version.workspace = true", 'version = "0.1.0"'))).toBe(false);
  expect(CrateVersion.packageName(member)).toBe("losos-a");
});

test("the lock moves this repository's crates and no dependency", () => {
  expect([...CrateVersion.ofLock(lock)]).toEqual([["losos-a", "0.8.0"]]);
  expect(CrateVersion.inLock(lock, new Set(["losos-a"]), "0.9.0")).toBe(lock.replace('"0.8.0"', '"0.9.0"'));
});

test("a dependency list that names this repository's crate by version moves with it", () => {
  const twice = [
    "version = 4\n",
    '[[package]]\nname = "losos-a"\nversion = "0.8.0"\ndependencies = [\n "losos-b 0.8.0",\n "serde 0.8.0",\n]\n',
    '[[package]]\nname = "losos-b"\nversion = "0.1.0"\nsource = "git+https://example.com/common#abc"\ndependencies = [\n "losos-c 0.1.0",\n]\n',
    '[[package]]\nname = "losos-b"\nversion = "0.8.0"\n',
    '[[package]]\nname = "losos-c"\nversion = "0.1.0"\nsource = "git+https://example.com/common#abc"\n',
    '[[package]]\nname = "serde"\nversion = "0.8.0"\nsource = "registry+https://example.com"\n',
  ].join("\n");
  const moved = CrateVersion.inLock(twice, new Set(["losos-a", "losos-b"]), "0.9.0");
  expect(moved).toContain('"losos-b 0.9.0"');
  expect(moved).toContain('"losos-c 0.1.0"');
  expect(moved).toContain('"serde 0.8.0"');
  expect(CrateVersion.missingInLock(moved)).toEqual([]);
  expect(CrateVersion.missingInLock(moved.replace('"losos-b 0.9.0"', '"losos-b 0.8.0"'))).toEqual(["losos-b 0.8.0"]);
});

test("a tag is written to every file that names the release", async () => {
  const conf = "admin-ui/app/src-tauri/tauri.conf.json";
  const top = await checkout({ "nix/version.nix": '"v0.8.0"\n', "Cargo.toml": root, "Cargo.lock": lock, "a/Cargo.toml": member, [conf]: app });
  expect(await new ReleaseTree(top).set("v0.9.0")).toEqual(["nix/version.nix", "Cargo.toml", "Cargo.lock", conf]);
  expect(CrateVersion.ofApp(await Bun.file(`${top}/${conf}`).text())).toBe("0.9.0");
  expect(await Bun.file(`${top}/nix/version.nix`).text()).toBe('"v0.9.0"\n');
  expect(await new ReleaseTree(top).set("v0.9.0")).toEqual([]);
  await rm(top, { recursive: true });
});

test("a crate outside the workspace does not stop the others", async () => {
  const fixture = '[package]\nname = "fixture"\nversion = "0.1.0"\n';
  const top = await checkout({ "nix/version.nix": '"v0.8.0"\n', "Cargo.toml": root, "Cargo.lock": lock, "a/Cargo.toml": member, "tests/fixture/Cargo.toml": fixture, "admin-ui/app/src-tauri/tauri.conf.json": app });
  expect(await new ReleaseTree(top).set("v0.9.0")).toContain("Cargo.toml");
  expect(await Bun.file(`${top}/tests/fixture/Cargo.toml`).text()).toBe(fixture);
  await rm(top, { recursive: true });
});

test("an older tag's crates keep the versions they were tagged with", async () => {
  const own = member.replace("version.workspace = true", 'version = "0.1.0"');
  const top = await checkout({ "flake/version.nix": '"v0.1.9"\n', "Cargo.toml": root, "Cargo.lock": lock, "a/Cargo.toml": own });
  expect(await new ReleaseTree(top).set("v0.2.0")).toEqual(["flake/version.nix"]);
  await rm(top, { recursive: true });
});
