import { expect, test } from "bun:test";
import {
  buildAria2Args,
  buildLanNetdev as boxBuildLanNetdev,
  buildSwtpmArgs as boxBuildSwtpmArgs,
  evaluateInstallPoll as boxEvaluateInstallPoll,
  releaseEndpoint,
  resolveReleaseAssets,
  selectDownloader,
} from "./box-edge-box/bootstrap.ts";
import {
  buildAria2Args as edgelessAria2Args,
  buildLanNetdev as edgelessBuildLanNetdev,
  buildSwtpmArgs as edgelessBuildSwtpmArgs,
  evaluateInstallPoll as edgelessEvaluateInstallPoll,
  releaseEndpoint as edgelessReleaseEndpoint,
  resolveReleaseAssets as edgelessResolveReleaseAssets,
  selectDownloader as edgelessSelectDownloader,
} from "./edgeless/bootstrap.ts";

test("box-edge-box: asks GitHub for the newest releases or one encoded tag", () => {
  expect(releaseEndpoint()).toBe("https://api.github.com/repos/dasmatus/losos/releases?per_page=20");
  expect(releaseEndpoint("v1.2.3")).toBe(
    "https://api.github.com/repos/dasmatus/losos/releases/tags/v1.2.3",
  );
  expect(releaseEndpoint("x/y")).toContain("/tags/x%2Fy");
});

test("box-edge-box: resolves release assets for light and full", () => {
  const release = {
    tag_name: "v1.2.3",
    html_url: "https://github.com/dasmatus/losos/releases/tag/v1.2.3",
    assets: [
      { name: "losos-edge-gateway-v1.2.3.qcow2", browser_download_url: "https://e/gateway", size: 10 },
      { name: "losos-edge-gateway-v1.2.3.qcow2.sha256", browser_download_url: "https://e/gateway.sha" },
      { name: "losos-demo-v1.2.3.qcow2", browser_download_url: "https://e/demo", size: 20 },
      { name: "losos-installer-v1.2.3.iso", browser_download_url: "https://e/iso", size: 30 },
      { name: "losos-installer-v1.2.3.iso.sha256", browser_download_url: "https://e/iso.sha" },
    ],
  };
  expect(resolveReleaseAssets(release, "light")).toEqual({
    ok: true,
    tag: "v1.2.3",
    htmlUrl: "https://github.com/dasmatus/losos/releases/tag/v1.2.3",
    assets: [
      {
        role: "edge-gateway",
        name: "losos-edge-gateway-v1.2.3.qcow2",
        url: "https://e/gateway",
        size: 10,
        sha256Url: "https://e/gateway.sha",
      },
      { role: "demo-disk", name: "losos-demo-v1.2.3.qcow2", url: "https://e/demo", size: 20 },
    ],
  });
  expect(resolveReleaseAssets(release, "full")).toEqual({
    ok: true,
    tag: "v1.2.3",
    htmlUrl: "https://github.com/dasmatus/losos/releases/tag/v1.2.3",
    assets: [
      {
        role: "edge-gateway",
        name: "losos-edge-gateway-v1.2.3.qcow2",
        url: "https://e/gateway",
        size: 10,
        sha256Url: "https://e/gateway.sha",
      },
      {
        role: "installer-iso",
        name: "losos-installer-v1.2.3.iso",
        url: "https://e/iso",
        size: 30,
        sha256Url: "https://e/iso.sha",
      },
    ],
  });
  const missing = resolveReleaseAssets({ tag_name: "v1.2.3", html_url: "https://e/rel", assets: [] }, "light");
  expect(missing.ok).toBe(false);
  if (!missing.ok) {
    expect(missing.error).toContain("losos-edge-gateway-v1.2.3.qcow2");
    expect(missing.error).toContain("losos-demo-v1.2.3.qcow2");
    expect(missing.error).toContain("https://e/rel");
  }
});

test("box-edge-box: builds aria2c arguments and falls back to curl or fetch", () => {
  expect(buildAria2Args("https://e/a", "/images", "a.qcow2")).toEqual([
    "-x", "16", "-s", "16", "-k", "1M", "--continue=true", "--auto-file-renaming=false",
    "--allow-overwrite=true", "--summary-interval=5", "-d", "/images", "-o", "a.qcow2", "https://e/a",
  ]);
  expect(selectDownloader((cmd) => (cmd === "aria2c" ? "/bin/aria2c" : null))).toEqual({
    kind: "aria2c",
    bin: "/bin/aria2c",
  });
  expect(selectDownloader((cmd) => (cmd === "curl" ? "/bin/curl" : null))).toMatchObject({
    kind: "curl",
    bin: "/bin/curl",
  });
  expect(selectDownloader(() => null)).toMatchObject({ kind: "fetch", bin: null });
});

test("edgeless: asks GitHub for the newest releases or one encoded tag", () => {
  expect(edgelessReleaseEndpoint()).toBe("https://api.github.com/repos/dasmatus/losos/releases?per_page=20");
  expect(edgelessReleaseEndpoint("v1.2.3")).toBe(
    "https://api.github.com/repos/dasmatus/losos/releases/tags/v1.2.3",
  );
  expect(edgelessReleaseEndpoint("x/y")).toContain("/tags/x%2Fy");
});

test("edgeless: resolves the demo disk or the installer ISO", () => {
  const release = {
    tag_name: "v1.2.3",
    html_url: "https://github.com/dasmatus/losos/releases/tag/v1.2.3",
    assets: [
      { name: "losos-demo-v1.2.3.qcow2", browser_download_url: "https://e/demo", size: 20 },
      { name: "losos-demo-v1.2.3.qcow2.sha256", browser_download_url: "https://e/demo.sha" },
      { name: "losos-installer-v1.2.3.iso", browser_download_url: "https://e/iso", size: 30 },
    ],
  };
  expect(edgelessResolveReleaseAssets(release, "demo")).toEqual({
    ok: true,
    tag: "v1.2.3",
    htmlUrl: "https://github.com/dasmatus/losos/releases/tag/v1.2.3",
    assets: [
      {
        role: "demo-disk",
        name: "losos-demo-v1.2.3.qcow2",
        url: "https://e/demo",
        size: 20,
        sha256Url: "https://e/demo.sha",
      },
    ],
  });
  expect(edgelessResolveReleaseAssets(release, "iso")).toEqual({
    ok: true,
    tag: "v1.2.3",
    htmlUrl: "https://github.com/dasmatus/losos/releases/tag/v1.2.3",
    assets: [
      { role: "installer-iso", name: "losos-installer-v1.2.3.iso", url: "https://e/iso", size: 30 },
    ],
  });
  const missing = edgelessResolveReleaseAssets(
    { tag_name: "v1.2.3", html_url: "https://e/rel", assets: [] },
    "demo",
  );
  expect(missing.ok).toBe(false);
  if (!missing.ok) {
    expect(missing.error).toContain("losos-demo-v1.2.3.qcow2");
    expect(missing.error).toContain("https://e/rel");
  }
});

test("edgeless: builds aria2c arguments and falls back to curl or fetch", () => {
  expect(edgelessAria2Args("https://e/a", "/images", "a.qcow2")).toEqual([
    "-x", "16", "-s", "16", "-k", "1M", "--continue=true", "--auto-file-renaming=false",
    "--allow-overwrite=true", "--summary-interval=5", "-d", "/images", "-o", "a.qcow2", "https://e/a",
  ]);
  expect(edgelessSelectDownloader((cmd) => (cmd === "aria2c" ? "/bin/aria2c" : null))).toEqual({
    kind: "aria2c",
    bin: "/bin/aria2c",
  });
  expect(edgelessSelectDownloader((cmd) => (cmd === "curl" ? "/bin/curl" : null))).toMatchObject({
    kind: "curl",
    bin: "/bin/curl",
  });
  expect(edgelessSelectDownloader(() => null)).toMatchObject({ kind: "fetch", bin: null });
});

for (const [name, buildSwtpmArgs, evaluateInstallPoll] of [
  ["box-edge-box", boxBuildSwtpmArgs, boxEvaluateInstallPoll],
  ["edgeless", edgelessBuildSwtpmArgs, edgelessEvaluateInstallPoll],
] as const) {
  test(`${name}: builds swtpm socket arguments`, () => {
    expect(buildSwtpmArgs("/tpm", "/tpm/swtpm-sock", "/tpm/swtpm.pid", "/tpm/swtpm.log")).toEqual([
      "socket", "--tpm2", "--tpmstate", "dir=/tpm", "--ctrl", "type=unixio,path=/tpm/swtpm-sock",
      "--pid", "file=/tpm/swtpm.pid", "--log", "file=/tpm/swtpm.log", "-d",
    ]);
  });
  test(`${name}: decides when an install poll is done or failed`, () => {
    const base = { alive: true, diskBytes: 64 * 1024 * 1024, quietPolls: 6, elapsedMs: 180_000 };
    expect(evaluateInstallPoll({ ...base, alive: false, diskBytes: 0 })).toBe("failed_exited_empty");
    expect(evaluateInstallPoll({ ...base, alive: false, diskBytes: 1024 * 1024 })).toBe("failed_exited_empty");
    expect(evaluateInstallPoll({ ...base, alive: false, diskBytes: 64 * 1024 * 1024 })).toBe("done");
    expect(evaluateInstallPoll({ ...base, diskBytes: 0 })).toBe("continue");
    expect(evaluateInstallPoll(base)).toBe("done");
    expect(evaluateInstallPoll({ ...base, elapsedMs: 150 * 60_000 })).toBe("failed_timeout");
  });
}

for (const [name, buildLanNetdev] of [
  ["box-edge-box", boxBuildLanNetdev],
  ["edgeless", edgelessBuildLanNetdev],
] as const) {
  test(`${name}: builds the QEMU multicast socket LAN netdev`, () => {
    expect(buildLanNetdev(23456)).toBe("socket,id=lan,mcast=230.0.0.1:23456,localaddr=127.0.0.1");
    expect(buildLanNetdev(23456)).not.toContain("vde");
    for (const bad of [1023, 65536, 1.5]) expect(() => buildLanNetdev(bad)).toThrow();
  });
}
