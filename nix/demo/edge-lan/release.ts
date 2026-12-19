// Download the edge gateway QCOW2 and installer ISO from the project's
// GitHub Releases, with their .sha256 sidecars when the release carries them.
// Nothing here evaluates or builds a LosOS flake.
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
  accessSync,
  constants as fsConstants,
  createReadStream,
  mkdirSync,
  readFileSync,
  realpathSync,
  rmSync,
  statSync,
  symlinkSync,
} from "node:fs";
import { join } from "node:path";
import { die, log } from "./ui.ts";
import { have } from "./tools.ts";

type Release = { tag: string; htmlUrl: string; assets: Map<string, string> };

async function fetchRelease(tag: string): Promise<Release> {
  const base = "https://api.github.com/repos/dasmatus/losos/releases";
  const url = tag ? `${base}/tags/${encodeURIComponent(tag)}` : `${base}/latest`;
  const headers: Record<string, string> = {
    Accept: "application/vnd.github+json",
    "User-Agent": "losos-edge-lan",
  };
  if (process.env.GITHUB_TOKEN) headers.Authorization = `Bearer ${process.env.GITHUB_TOKEN}`;
  const res = await fetch(url, { headers });
  if (!res.ok) {
    if (res.status === 404 && !tag) {
      die(
        "GitHub releases/latest returned HTTP 404. If you are testing a pre-release, " +
          "pass --tag <tag> or set LOSOS_RELEASE_TAG.",
      );
    }
    die(`GitHub ${url} returned HTTP ${res.status}: ${(await res.text()).slice(0, 300)}`);
  }
  const doc = (await res.json()) as {
    tag_name?: string;
    html_url?: string;
    assets?: { name?: string; browser_download_url?: string }[];
  };
  if (!doc.tag_name || !doc.html_url) die(`GitHub ${url} answered without a tag or html_url`);
  const assets = new Map<string, string>();
  for (const asset of doc.assets ?? []) {
    if (asset.name && asset.browser_download_url) assets.set(asset.name, asset.browser_download_url);
  }
  return { tag: doc.tag_name, htmlUrl: doc.html_url, assets };
}

function fileNonEmpty(path: string): boolean {
  try {
    return statSync(path).size > 0;
  } catch {
    return false;
  }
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

async function download(url: string, dir: string, file: string): Promise<void> {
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
    if (p.status !== 0) die(`aria2c failed for ${file} (${p.status ?? "signal"})`);
    return;
  }
  log(`aria2c not found; using ${have("curl") ? "curl" : "fetch"}; install aria2 for faster downloads`);
  if (have("curl")) {
    const p = spawnSync("curl", ["-fSL", "-C", "-", "-o", dest, url], { stdio: "inherit" });
    if (p.error) die(`curl: ${p.error.message}`);
    if (p.status !== 0) die(`curl failed for ${file} (${p.status ?? "signal"})`);
    return;
  }
  const res = await fetch(url, { redirect: "follow" });
  if (!res.ok) die(`fetch ${url}: HTTP ${res.status}`);
  await Bun.write(dest, res);
}

async function fetchAsset(release: Release, name: string, dir: string): Promise<string> {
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
  await download(url, dir, name);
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

function readableFile(path: string, what: string): string {
  try {
    const real = realpathSync(path);
    accessSync(real, fsConstants.R_OK);
    return real;
  } catch {
    die(`no ${what} at ${path}`);
  }
}

function link(target: string, path: string): void {
  rmSync(path, { force: true });
  symlinkSync(target, path);
}

export async function build(args: string[], state: string, tagEnv: string): Promise<void> {
  let tagArg = "";
  let isoArg = "";
  let edgeArg = "";
  for (let i = 0; i < args.length; i++) {
    const arg = args[i];
    if (arg === "--tag") {
      if (++i >= args.length) die("build: --tag needs a tag");
      tagArg = args[i];
    } else if (arg === "--iso") {
      if (++i >= args.length) die("build: --iso needs a path");
      isoArg = args[i];
    } else if (arg === "--edge-qcow2") {
      if (++i >= args.length) die("build: --edge-qcow2 needs a path");
      edgeArg = args[i];
    } else {
      die(`build: unknown argument ${arg}`);
    }
  }
  let release: Release | null = null;
  if (!isoArg || !edgeArg) {
    release = await fetchRelease(tagArg || tagEnv);
    log(`release ${release.tag}: ${release.htmlUrl}`);
  }
  const images = join(state, "images");
  mkdirSync(images, { recursive: true });
  const isoName = `losos-installer-${release?.tag}.iso`;
  const edgeName = `losos-edge-gateway-${release?.tag}.qcow2`;
  const iso = isoArg ? readableFile(isoArg, "ISO") : await fetchAsset(release!, isoName, images);
  const edge = edgeArg ? readableFile(edgeArg, "edge image") : await fetchAsset(release!, edgeName, images);
  link(iso, join(state, "losos.iso"));
  link(edge, join(state, "edge-base.qcow2"));
  log(`images ready: ${join(state, "losos.iso")} and ${join(state, "edge-base.qcow2")}`);
}
