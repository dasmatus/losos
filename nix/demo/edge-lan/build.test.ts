import { afterEach, expect, test } from "bun:test";
import { parseBuildArgs } from "./build.ts";
import { fetchRelease } from "./release.ts";

const realFetch = globalThis.fetch;
afterEach(() => void (globalThis.fetch = realFetch));

const nothing = { tag: "", iso: false, isoPath: "", diskPath: "", edgePath: "" };

test("the boxes come from the demo disk unless the ISO is asked for", () => {
  expect(parseBuildArgs([])).toEqual(nothing);
  expect(parseBuildArgs(["--iso"])).toEqual({ ...nothing, iso: true });
  expect(parseBuildArgs(["--iso", "--tag", "v1"])).toEqual({ ...nothing, iso: true, tag: "v1" });
  expect(parseBuildArgs(["--iso", "a.iso", "--edge-qcow2", "e"])).toEqual({ ...nothing, iso: true, isoPath: "a.iso", edgePath: "e" });
  expect(parseBuildArgs(["--demo-qcow2", "d"])).toEqual({ ...nothing, diskPath: "d" });
});

test("arguments that do not fit are refused", () => {
  expect(() => parseBuildArgs(["--tag"])).toThrow("needs a tag");
  expect(() => parseBuildArgs(["--demo-qcow2", "--iso"])).toThrow("needs a path");
  expect(() => parseBuildArgs(["--iso", "--demo-qcow2", "d"])).toThrow("give one");
  expect(() => parseBuildArgs(["--nope"])).toThrow("unknown argument --nope");
});

test("the demo disk's address is the registry, and the ISO's is the release", async () => {
  const names = ["losos-edge-gateway-v1.qcow2", "losos-demo-v1.qcow2.sha256", "losos-installer-v1.iso"];
  const release = { tag_name: "v1", html_url: "https://e/v1", assets: names.map((name) => ({ name, browser_download_url: `https://e/${name}` })) };
  globalThis.fetch = (async () => Response.json([release])) as unknown as typeof fetch;
  expect((await fetchRelease("", "light")).assets.get("losos-demo-v1.qcow2")).toBe("https://ghcr.io/v2/dasmatus/losos-demo-qcow2");
  expect((await fetchRelease("", "full")).assets.get("losos-installer-v1.iso")).toBe("https://e/losos-installer-v1.iso");
});
