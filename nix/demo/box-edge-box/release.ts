/** Release lookup and stage2 helpers used by the box-edge-box demo and its tests. */

export type ReleaseAsset = { name?: unknown; browser_download_url?: unknown; size?: unknown };
export type Release = { tag_name?: unknown; html_url?: unknown; assets?: unknown; draft?: unknown };
export type ResolvedAsset = { role: string; name: string; url: string; size: number; sha256Url?: string };
export type ReleaseResult = { ok: true; tag: string; htmlUrl: string; assets: ResolvedAsset[] } | { ok: false; error: string };

enum DemoSource {
  ApiBase = "https://api.github.com/repos/dasmatus/losos/releases",
  DemoRegistry = "https://ghcr.io/v2/dasmatus/losos-demo-qcow2",
}

export enum AssetRole {
  Edge = "edge-gateway",
  Iso = "installer-iso",
  Demo = "demo-disk",
}

export class ReleaseLookup {
  static endpoint(tag?: string): string {
    const trimmed = typeof tag === "string" ? tag.trim() : "";
    return trimmed ? `${DemoSource.ApiBase}/tags/${encodeURIComponent(trimmed)}` : `${DemoSource.ApiBase}?per_page=20`;
  }

  static resolve(release: Release, mode: "full" | "light"): ReleaseResult {
    const tag = typeof release?.tag_name === "string" ? release.tag_name.trim() : "";
    const htmlUrl = typeof release?.html_url === "string" ? release.html_url : "";
    if (!tag) return { ok: false, error: `GitHub release JSON has no tag_name${htmlUrl ? ` (${htmlUrl})` : ""}` };
    const assets: ReleaseAsset[] = Array.isArray(release.assets) ? (release.assets as ReleaseAsset[]) : [];
    const required = [{ role: AssetRole.Edge, name: `losos-edge-gateway-${tag}.qcow2` },
      mode === "full" ? { role: AssetRole.Iso, name: `losos-installer-${tag}.iso` } : { role: AssetRole.Demo, name: `losos-demo-${tag}.qcow2` }];
    const missing: string[] = [];
    const resolved: ResolvedAsset[] = [];
    for (const want of required) {
      const found = assets.find((a) => a?.name === want.name);
      const sidecar = assets.find((a) => a?.name === `${want.name}.sha256`);
      const shaUrl = typeof sidecar?.browser_download_url === "string" ? sidecar.browser_download_url : undefined;
      const url = typeof found?.browser_download_url === "string" ? found.browser_download_url : shaUrl && want.role === AssetRole.Demo ? DemoSource.DemoRegistry : "";
      if (!url) { missing.push(want.name); continue; }
      const size = typeof found?.size === "number" && Number.isFinite(found.size) && found.size >= 0 ? found.size : 0;
      resolved.push({ role: want.role, name: want.name, url, size, ...(shaUrl ? { sha256Url: shaUrl } : {}) });
    }
    if (missing.length > 0) return { ok: false, error: `release ${tag} (${htmlUrl || "no html_url"}) is missing required asset(s): ${missing.join(", ")}` };
    return { ok: true, tag, htmlUrl, assets: resolved };
  }

  static pick(releases: Release[], mode: "full" | "light"): Release {
    return releases.find((r) => r.draft !== true && ReleaseLookup.resolve(r, mode).ok) ?? releases[0] ?? {};
  }

  static async directUrl(url: string, sha: string): Promise<string> {
    const registry = "https://ghcr.io/v2/";
    if (!url.startsWith(registry)) return url;
    const pass = (await (await fetch("https://ghcr.io/token?scope=repository:" + url.slice(registry.length) + ":pull")).json()) as { token?: string };
    const blob = await fetch(url + "/blobs/sha256:" + sha, { redirect: "manual", headers: { Authorization: "Bearer " + pass.token } });
    const location = blob.headers.get("location");
    if (!location) throw new Error("the registry answered HTTP " + blob.status + " for " + url);
    return location;
  }
}

export class QemuArgs {
  static aria2(url: string, destDir: string, filename: string): string[] {
    return ["-x", "16", "-s", "16", "-k", "1M", "--continue=true", "--auto-file-renaming=false", "--allow-overwrite=true", "--summary-interval=5", "-d", destDir, "-o", filename, url];
  }

  static swtpm(tpmDir: string, sock: string, pidFile: string, logFile: string): string[] {
    return ["socket", "--tpm2", "--tpmstate", "dir=" + tpmDir, "--ctrl", "type=unixio,path=" + sock, "--pid", "file=" + pidFile, "--log", "file=" + logFile, "-d"];
  }

  static lanNetdev(port: number): string {
    if (!Number.isInteger(port) || port < 1024 || port > 65535) throw new Error(`LAN port must be an integer in 1024..65535, not ${port}`);
    return `socket,id=lan,mcast=230.0.0.1:${port},localaddr=127.0.0.1`;
  }

  static officialEdge(value?: string): string {
    const url = value?.trim() || "https://losos-edge.onrender.com";
    if (url !== "none" && !/^https?:\/\/[A-Za-z0-9._:\/-]+$/.test(url)) throw new Error(`the official edge is an http(s) address or none, not ${url}`);
    return url === "none" ? "" : url;
  }

  static edge(url: string): string[] { return url ? ["-smbios", "type=11,value=io.systemd.credential:losos.edge-url=" + url] : []; }

  static slow(kvm: boolean): string[] { return kvm ? [] : ["-smbios", "type=11,value=io.systemd.boot.kernel-cmdline-extra=systemd.default_device_timeout_sec=900"]; }

  static installPoll(s: { alive: boolean; diskBytes: number; quietPolls: number; elapsedMs: number; minInstalledBytes?: number; minElapsedMs?: number; quietNeeded?: number; maxElapsedMs?: number }): "continue" | "done" | "failed_exited_empty" | "failed_timeout" {
    const minInstalledBytes = s.minInstalledBytes ?? 64 * 1024 * 1024, minElapsedMs = s.minElapsedMs ?? 180_000, quietNeeded = s.quietNeeded ?? 6, maxElapsedMs = s.maxElapsedMs ?? 150 * 60_000;
    if (!s.alive) return s.diskBytes >= minInstalledBytes ? "done" : "failed_exited_empty";
    if (s.elapsedMs >= maxElapsedMs) return "failed_timeout";
    if (s.diskBytes >= minInstalledBytes && s.elapsedMs >= minElapsedMs && s.quietPolls >= quietNeeded) return "done";
    return "continue";
  }

  static downloader(whichFn: (cmd: string) => string | null): { kind: "aria2c" | "curl" | "fetch"; bin: string | null; note?: string } {
    const aria = whichFn("aria2c");
    if (aria) return { kind: "aria2c", bin: aria };
    const note = "aria2c is missing; install aria2 for faster parallel downloads.", curl = whichFn("curl");
    if (curl) return { kind: "curl", bin: curl, note: `${note} Falling back to curl.` };
    return { kind: "fetch", bin: null, note: `${note} Falling back to built-in fetch().` };
  }
}

export function releaseEndpoint(tag?: string): string { return ReleaseLookup.endpoint(tag); }
export function resolveReleaseAssets(release: Release, mode: "full" | "light"): ReleaseResult { return ReleaseLookup.resolve(release, mode); }
export function pickRelease(releases: Release[], mode: "full" | "light"): Release { return ReleaseLookup.pick(releases, mode); }
export function directUrl(url: string, sha: string): Promise<string> { return ReleaseLookup.directUrl(url, sha); }
export function buildAria2Args(url: string, destDir: string, filename: string): string[] { return QemuArgs.aria2(url, destDir, filename); }
export function buildSwtpmArgs(tpmDir: string, sock: string, pidFile: string, logFile: string): string[] { return QemuArgs.swtpm(tpmDir, sock, pidFile, logFile); }
export function buildLanNetdev(port: number): string { return QemuArgs.lanNetdev(port); }
export function officialEdge(value?: string): string { return QemuArgs.officialEdge(value); }
export function buildEdgeArgs(url: string): string[] { return QemuArgs.edge(url); }
export function buildSlowArgs(kvm: boolean): string[] { return QemuArgs.slow(kvm); }
export function evaluateInstallPoll(s: { alive: boolean; diskBytes: number; quietPolls: number; elapsedMs: number; minInstalledBytes?: number; minElapsedMs?: number; quietNeeded?: number; maxElapsedMs?: number }): "continue" | "done" | "failed_exited_empty" | "failed_timeout" { return QemuArgs.installPoll(s); }
export function selectDownloader(whichFn: (cmd: string) => string | null): { kind: "aria2c" | "curl" | "fetch"; bin: string | null; note?: string } { return QemuArgs.downloader(whichFn); }
