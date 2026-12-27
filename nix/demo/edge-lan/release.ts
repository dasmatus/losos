// Download the edge gateway QCOW2 and the boxes' preinstalled demo disk (or,
// with --iso, the installer ISO), checked against their .sha256 sidecars. The
// demo disk is too large for a GitHub release and comes from ghcr.io.
// Nothing here evaluates or builds a LosOS flake.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  accessSync,
  constants as fsConstants,
  createReadStream,
  readFileSync,
  realpathSync,
  rmSync,
} from "node:fs";
import { join } from "node:path";
import { directUrl, pickRelease, releaseEndpoint, resolveReleaseAssets } from "../box-edge-box/bootstrap.ts";
import { fileNonEmpty } from "./host.ts";
import { die, log } from "./ui.ts";
import { have } from "./tools.ts";

type Mode = "light" | "full";
export type Release = { tag: string; htmlUrl: string; assets: Map<string, string> };

export async function fetchRelease(tag: string, mode: Mode): Promise<Release> {
  const url = releaseEndpoint(tag);
  const headers: Record<string, string> = {
    Accept: "application/vnd.github+json",
    "User-Agent": "losos-edge-lan",
  };
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  const res = await fetch(url, { headers });
  if (!res.ok) {
    die(`GitHub ${url} returned HTTP ${res.status}: ${(await res.text()).slice(0, 300)}`);
  }
  const found = await res.json();
  const doc = (tag ? found : pickRelease(found, mode)) as {
    tag_name?: string;
    html_url?: string;
    assets?: { name?: string; browser_download_url?: string }[];
  };
  if (!doc.tag_name || !doc.html_url) die(`GitHub ${url} answered without a tag or html_url`);
  const assets = new Map<string, string>();
  for (const asset of doc.assets ?? []) {
    if (asset.name && asset.browser_download_url) assets.set(asset.name, asset.browser_download_url);
  }
  const resolved = resolveReleaseAssets(doc, mode);
  if (resolved.ok) for (const asset of resolved.assets) assets.set(asset.name, asset.url);
  return { tag: doc.tag_name, htmlUrl: doc.html_url, assets };
}

function sidecarHash(path: string): string {
  return (readFileSync(path, "utf8").trim().split(/\s+/)[0] ?? "").toLowerCase();
}

async function sha256File(path: string): Promise<string> {
  const hash = createHash("sha256");
  await new Promise<void>((resolveHash, rejectHash) => {
    const stream = createReadStream(path);
    stream.on("data", (chunk) => hash.update(chunk));
    stream.on("error", rejectHash);
    stream.on("end", () => resolveHash());
  });
  return hash.digest("hex");
}

async function verified(path: string, sidecar: string | null): Promise<boolean> {
  if (!fileNonEmpty(path)) return false;
  if (!sidecar || !fileNonEmpty(sidecar)) return true;
  if ((await sha256File(path)) === sidecarHash(sidecar)) return true;
  log(`${path}: checksum mismatch`);
  return false;
}

async function tryDownload(url: string, dir: string, file: string): Promise<boolean> {
  const dest = join(dir, file);
  if (have("aria2c")) {
    const p = spawnSync(
      "aria2c",
      [
        "-x", "16", "-s", "16", "-k", "1M",
        "--continue=true", "--auto-file-renaming=false", "--allow-overwrite=true",
        "--summary-interval=5", "-d", dir, "-o", file, url,
      ],
      { stdio: "inherit" },
    );
    if (p.error) die(`aria2c: ${p.error.message}`);
    return p.status === 0;
  }
  log(`aria2c not found; using ${have("curl") ? "curl" : "fetch"}; install aria2 for faster downloads`);
  if (have("curl")) {
    const p = spawnSync("curl", ["-fSL", "-C", "-", "-o", dest, url], { stdio: "inherit" });
    if (p.error) die(`curl: ${p.error.message}`);
    return p.status === 0;
  }
  const res = await fetch(url, { redirect: "follow" });
  if (!res.ok) return false;
  await Bun.write(dest, res);
  return true;
}

// A registry address lasts ten minutes, so each try asks for a new one and
// carries on from what is there.
async function download(url: string, dir: string, file: string, sha = ""): Promise<void> {
  for (let tries = 0; tries < 5; tries++) {
    if (await tryDownload(await directUrl(url, sha), dir, file)) return;
  }
  die(`could not download ${file}`);
}

export async function fetchAsset(release: Release, name: string, dir: string): Promise<string> {
  const url = release.assets.get(name);
  if (!url) {
    die(`release ${release.htmlUrl} has no asset ${name}; refusing to fall back to a Nix build`);
  }
  const dest = join(dir, name);
  const sidecarName = `${name}.sha256`;
  const sidecarUrl = release.assets.get(sidecarName);
  const sidecarPath = sidecarUrl ? join(dir, sidecarName) : null;
  if (await verified(dest, sidecarPath)) {
    log(`${name}: cached`);
    return dest;
  }
  rmSync(dest, { force: true });
  if (sidecarUrl && sidecarPath) {
    if (!(await verified(sidecarPath, null))) {
      rmSync(sidecarPath, { force: true });
      await download(sidecarUrl, dir, sidecarName);
    }
  }
  log(`downloading ${name} from ${release.htmlUrl}`);
  await download(url, dir, name, sidecarPath ? sidecarHash(sidecarPath) : "");
  if (sidecarPath) {
    const want = sidecarHash(sidecarPath);
    const got = await sha256File(dest);
    if (want !== got) {
      rmSync(dest, { force: true });
      die(`${name}: sha256 ${got} does not match ${sidecarName} (${want})`);
    }
  }
  return dest;
}

export function readableFile(path: string, what: string): string {
  try {
    const real = realpathSync(path);
    accessSync(real, fsConstants.R_OK);
    return real;
  } catch {
    die(`no ${what} at ${path}`);
  }
}
