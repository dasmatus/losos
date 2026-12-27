import { afterEach, expect, test } from "bun:test";
import { buildSlowArgs as boxSlow, directUrl as boxUrl, pickRelease as boxPick, resolveReleaseAssets as boxAssets } from "./box-edge-box/bootstrap.ts";
import { buildSlowArgs as edgelessSlow, directUrl as edgelessUrl, pickRelease as edgelessPick, resolveReleaseAssets as edgelessAssets } from "./edgeless/bootstrap.ts";

const realFetch = globalThis.fetch;
afterEach(() => void (globalThis.fetch = realFetch));

const registry = "https://ghcr.io/v2/dasmatus/losos-demo-qcow2";

// A release as the workflow publishes it: the demo disk is only its checksum there.
function published(tag: string, extra: object = {}) {
  const names = [`losos-edge-gateway-${tag}.qcow2`, `losos-demo-${tag}.qcow2.sha256`, `losos-installer-${tag}.iso`];
  return { tag_name: tag, assets: names.map((name) => ({ name, browser_download_url: `https://e/${name}` })), ...extra };
}

const lists = {
  onlyPre: [published("v0.9.0", { prerelease: true }), published("v0.8.0", { prerelease: true })],
  stable: [published("v1.1.0", { prerelease: true }), published("v1.0.0"), published("v0.9.0")],
  unfinished: [published("v0.9.0", { draft: true }), { tag_name: "v0.8.1", assets: [] }, published("v0.8.0", { prerelease: true })],
};

test("the newest tagged release with its images is taken, pre-release or not", () => {
  for (const pick of [(l: object[]) => boxPick(l, "light"), (l: object[]) => boxPick(l, "full"), (l: object[]) => edgelessPick(l, "demo"), (l: object[]) => edgelessPick(l, "iso")]) {
    expect(pick(lists.onlyPre).tag_name).toBe("v0.9.0");
    expect(pick(lists.stable).tag_name).toBe("v1.1.0");
    expect(pick(lists.unfinished).tag_name).toBe("v0.8.0");
    expect(pick([{ tag_name: "v0.8.1", assets: [] }]).tag_name).toBe("v0.8.1");
    expect(pick([])).toEqual({});
  }
});

test("the demo disk comes from the registry when the release has only its checksum", () => {
  const disk = { role: "demo-disk", name: "losos-demo-v0.8.0.qcow2", url: registry, size: 0, sha256Url: "https://e/losos-demo-v0.8.0.qcow2.sha256" };
  for (const found of [boxAssets(published("v0.8.0"), "light"), edgelessAssets(published("v0.8.0"), "demo")]) {
    expect(found.ok && found.assets.at(-1)).toEqual(disk);
  }
});

for (const [name, directUrl] of [["box-edge-box", boxUrl], ["edgeless", edgelessUrl]] as const) {
  test(`${name}: a registry image is asked for by its checksum, with a pass`, async () => {
    const asked: string[] = [];
    globalThis.fetch = (async (url: string, init?: RequestInit) => {
      asked.push(url, String(new Headers(init?.headers).get("authorization")));
      if (url.includes("/token")) return Response.json({ token: "pass" });
      return new Response(null, { status: 307, headers: { location: "https://store.test/disk" } });
    }) as typeof fetch;
    expect(await directUrl(registry, "abc")).toBe("https://store.test/disk");
    expect(asked).toEqual([
      "https://ghcr.io/token?scope=repository:dasmatus/losos-demo-qcow2:pull", "null",
      `${registry}/blobs/sha256:abc`, "Bearer pass",
    ]);
    expect(await directUrl("https://e/gateway", "abc")).toBe("https://e/gateway");
  });

  test(`${name}: a registry that refuses is an error, not a download`, async () => {
    globalThis.fetch = (async () => Response.json({}, { status: 403 })) as unknown as typeof fetch;
    expect(directUrl(registry, "abc")).rejects.toThrow("HTTP 403");
  });
}

test("only an emulated VM waits longer for its disk", () => {
  for (const slow of [boxSlow, edgelessSlow]) {
    expect(slow(true)).toEqual([]);
    expect(slow(false)[1]).toEndWith("kernel-cmdline-extra=systemd.default_device_timeout_sec=900");
  }
});
