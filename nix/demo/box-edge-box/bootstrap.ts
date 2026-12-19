#!/usr/bin/env bun
// LosOS box, edge, box demo: stage one.
//
//   curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.ts | bun run -
//
// Surveys this machine, picks full (two boxes installed from the installer ISO,
// with KVM, 14 GiB and 60 GB) or light (two boxes from the demo disk, 6 GiB and
// 15 GB), resolves the GitHub release's pre-built assets, writes
// $LOSOS_DEMO_DIR/stage2.ts and runs it. Images come from GitHub Releases into
// <dir>/images with aria2c (or curl / fetch) and are checked against their
// .sha256 sidecars. No Nix flake is evaluated or built; QEMU, VDE, swtpm and
// OVMF are used from the system, with Nix only a fallback for a missing runtime
// tool. --host-mdns is the only step that needs root (sudo, doas, run0, or
// LOSOS_DEMO_SU).
//
// Options (after `bun run - --` when piped):
//   --full | --light   pick the size instead of letting the checks pick
//   --tag TAG          fetch this release tag instead of releases/latest
//   --pull             accepted for older scripts; no effect
//   --host-mdns        join this machine to the VMs' network for .local names
//   --write-only       write stage two and stop
//   --dir DIR          where stage two and the VMs live (default ~/.local/share/losos-demo)
//
// Environment: LOSOS_DEMO_MODE, LOSOS_DEMO_DIR, LOSOS_RELEASE_TAG,
// LOSOS_DEMO_HOST_MDNS=1, and LOSOS_NIX_ARGS for extra `nix` fallback arguments.
import { spawnSync, spawn } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { cpus, homedir } from "node:os";
import { dirname, join, resolve } from "node:path";
type ReleaseAsset = { name?: unknown; browser_download_url?: unknown; size?: unknown };
type Release = { tag_name?: unknown; html_url?: unknown; assets?: unknown };
export type ResolvedAsset = { role: string; name: string; url: string; size: number; sha256Url?: string };
export type ReleaseResult = { ok: true; tag: string; htmlUrl: string; assets: ResolvedAsset[] } | { ok: false; error: string };
const apiBase = "https://api.github.com/repos/dasmatus/losos/releases";
const assetRoles = { edge: "edge-gateway", iso: "installer-iso", demo: "demo-disk" };
export function releaseEndpoint(tag?: string): string {
  const trimmed = typeof tag === "string" ? tag.trim() : "";
  return trimmed ? `${apiBase}/tags/${encodeURIComponent(trimmed)}` : `${apiBase}/latest`;
}
export function resolveReleaseAssets(release: Release, mode: "full" | "light"): ReleaseResult {
  const tag = typeof release?.tag_name === "string" ? release.tag_name.trim() : "";
  const htmlUrl = typeof release?.html_url === "string" ? release.html_url : "";
  if (!tag) return { ok: false, error: `GitHub release JSON has no tag_name${htmlUrl ? ` (${htmlUrl})` : ""}` };
  const assets: ReleaseAsset[] = Array.isArray(release.assets) ? (release.assets as ReleaseAsset[]) : [];
  const required = [{ role: assetRoles.edge, name: `losos-edge-gateway-${tag}.qcow2` },
    mode === "full" ? { role: assetRoles.iso, name: `losos-installer-${tag}.iso` } : { role: assetRoles.demo, name: `losos-demo-${tag}.qcow2` }];
  const missing: string[] = [];
  const resolved: ResolvedAsset[] = [];
  for (const want of required) {
    const found = assets.find((a) => a?.name === want.name);
    const url = typeof found?.browser_download_url === "string" ? found.browser_download_url : "";
    if (!found || !url) { missing.push(want.name); continue; }
    const sidecar = assets.find((a) => a?.name === `${want.name}.sha256`);
    const shaUrl = typeof sidecar?.browser_download_url === "string" ? sidecar.browser_download_url : undefined;
    const size = typeof found.size === "number" && Number.isFinite(found.size) && found.size >= 0 ? found.size : 0;
    resolved.push({ role: want.role, name: want.name, url, size, ...(shaUrl ? { sha256Url: shaUrl } : {}) });
  }
  if (missing.length > 0) return {
    ok: false,
    error: `release ${tag} (${htmlUrl || "no html_url"}) is missing required asset(s): ${missing.join(", ")}`,
  };
  return { ok: true, tag, htmlUrl, assets: resolved };
}
export function buildAria2Args(url: string, destDir: string, filename: string): string[] {
  return ["-x", "16", "-s", "16", "-k", "1M", "--continue=true", "--auto-file-renaming=false", "--allow-overwrite=true", "--summary-interval=5", "-d", destDir, "-o", filename, url];
}
export function buildSwtpmArgs(tpmDir: string, sock: string, pidFile: string, logFile: string): string[] { return ["socket", "--tpm2", "--tpmstate", "dir=" + tpmDir, "--ctrl", "type=unixio,path=" + sock, "--pid", "file=" + pidFile, "--log", "file=" + logFile, "-d"]; }
export function evaluateInstallPoll(s: { alive: boolean; diskBytes: number; quietPolls: number; elapsedMs: number; minInstalledBytes?: number; minElapsedMs?: number; quietNeeded?: number; maxElapsedMs?: number }): "continue" | "done" | "failed_exited_empty" | "failed_timeout" {
  const minInstalledBytes = s.minInstalledBytes ?? 64 * 1024 * 1024, minElapsedMs = s.minElapsedMs ?? 180_000, quietNeeded = s.quietNeeded ?? 6, maxElapsedMs = s.maxElapsedMs ?? 150 * 60_000;
  if (!s.alive) return s.diskBytes >= minInstalledBytes ? "done" : "failed_exited_empty";
  if (s.elapsedMs >= maxElapsedMs) return "failed_timeout";
  if (s.diskBytes >= minInstalledBytes && s.elapsedMs >= minElapsedMs && s.quietPolls >= quietNeeded) return "done";
  return "continue";
}
export function selectDownloader(whichFn: (cmd: string) => string | null): { kind: "aria2c" | "curl" | "fetch"; bin: string | null; note?: string } {
  const aria = whichFn("aria2c");
  if (aria) return { kind: "aria2c", bin: aria };
  const note = "aria2c is missing; install aria2 for faster parallel downloads.", curl = whichFn("curl");
  if (curl) return { kind: "curl", bin: curl, note: `${note} Falling back to curl.` };
  return { kind: "fetch", bin: null, note: `${note} Falling back to built-in fetch().` };
}
function say(...lines: string[]): void { console.log(...lines); }
function die(message: string): never { process.stderr.write(`losos-demo: ${message}\n`); process.exit(1); }
function row(label: string, value: string, note: string = ""): void { say(`  ${label.padEnd(10)} ${value.padEnd(34)} ${note}`); }
function which(cmd: string): string | null {
  const p = spawnSync("which", [cmd], { encoding: "utf8" });
  const out = p.status === 0 ? (p.stdout ?? "").trim().split("\n")[0] ?? "" : "";
  return out || null;
}
async function fetchRelease(tag?: string): Promise<Release> {
  const endpoint = releaseEndpoint(tag);
  let response: Response;
  try {
    response = await fetch(endpoint, { headers: { "User-Agent": "losos-demo", "Accept": "application/vnd.github+json" } });
  } catch (error) {
    die(`could not reach GitHub at ${endpoint} (${(error as Error).message})`);
  }
  if (response.status === 404) {
    if (tag) die(`GitHub release tag "${tag}" returned HTTP 404 at ${endpoint}`);
    die(`GitHub releases/latest returned HTTP 404 at ${endpoint}: no non-prerelease release is published yet. If you are testing a pre-release, pass --tag <tag>.`);
  }
  if (!response.ok) die(`GitHub ${endpoint} answered HTTP ${response.status}`);
  try { return (await response.json()) as Release; }
  catch { die(`GitHub ${endpoint} returned invalid JSON`); }
}
const ovmfCandidates = [
  "/usr/share/OVMF/OVMF_CODE_4M.fd",
  "/usr/share/OVMF/OVMF_CODE.fd",
  "/usr/share/edk2/x64/OVMF_CODE.fd",
  "/usr/share/edk2-ovmf/x64/OVMF_CODE.fd",
  "/usr/share/qemu/OVMF.fd",
];
async function main(): Promise<void> {
  const env = process.env as Record<string, string | undefined>;
  let mode = env.LOSOS_DEMO_MODE ?? "auto";
  let dir = env.LOSOS_DEMO_DIR ?? `${env.XDG_DATA_HOME ?? join(homedir(), ".local", "share")}/losos-demo`;
  let tag = env.LOSOS_RELEASE_TAG ?? "";
  const nixArgs = env.LOSOS_NIX_ARGS ?? "";
  let writeOnly = false;
  let hostMdns = env.LOSOS_DEMO_HOST_MDNS === "1";
  const argv = process.argv.slice(2);
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === "--full") mode = "full";
    else if (a === "--light") mode = "light";
    else if (a === "--pause" || a === "--pull") continue;
    else if (a === "--host-mdns") hostMdns = true;
    else if (a === "--write-only") writeOnly = true;
    else if (a === "--dir") {
      if (i + 1 >= argv.length) die("--dir needs a folder");
      dir = argv[++i];
    } else if (a === "--tag") {
      if (i + 1 >= argv.length) die("--tag needs a release tag");
      tag = argv[++i];
    } else if (a === "-h" || a === "--help") {
      const head = readFileSync(resolve(process.argv[1] ?? import.meta.path), "utf8").split("\n").slice(1, 22).map((line) => line.replace(/^\/\/ ?/, "")).join("\n");
      console.log(head);
      process.exit(0);
    } else die(`unknown option ${a} (try --help)`);
  }
  // ── What this machine has ─────────────────────────────────────────────────
  say("LosOS box, edge, box demo");
  say("");
  say("This machine:");
  const run = (cmd: string, args: string[]) => spawnSync(cmd, args, { encoding: "utf8" }).stdout?.trim() ?? "";
  const exists = (path: string) => spawnSync("test", ["-e", path]).status === 0;
  const osType = run("uname", ["-s"]);
  const uarch = run("uname", ["-m"]);
  if (osType !== "Linux") die(`the demo runs its VMs on Linux; this is ${osType || "unknown"}`);
  if (uarch !== "x86_64") die(`LosOS is built for x86_64; this machine is ${uarch}`);
  row("system", `${osType} ${uarch}`, "ok");
  const kvmNode = "/dev/kvm";
  const kvm = spawnSync("test", ["-r", kvmNode]).status === 0 && spawnSync("test", ["-w", kvmNode]).status === 0;
  if (kvm) row("KVM", "/dev/kvm", "ok");
  else if (exists(kvmNode)) row("KVM", "/dev/kvm is there, not usable", "add yourself to the kvm group for a fast demo");
  else row("KVM", "none", "the VMs run in software emulation");
  row("processors", String(Math.max(1, cpus().length)), "");
  const procMem = readFileSync("/proc/meminfo", "utf8");
  const memKbOf = (name: string) => Number(procMem.match(new RegExp(`^${name}:\\s+(\\d+) kB`, "m"))?.[1] ?? 0);
  const memGib = Math.floor(memKbOf("MemTotal") / 1048576);
  const availGib = Math.floor(memKbOf("MemAvailable") / 1048576);
  row("memory", `${memGib} GiB, ${availGib} GiB free`, "");
  mkdirSync(dir, { recursive: true });
  dir = resolve(dir);
  function dfGiBFree(path: string): number {
    const p = spawnSync("df", ["-Pk", path], { encoding: "utf8" }); if (p.status !== 0) return 0;
    const free = Number((p.stdout?.split("\n")[1] ?? "").split(/\s+/)[3]); return Number.isFinite(free) ? Math.floor(free / 1e6) : 0;
  }
  const diskGb = dfGiBFree(dir);
  row("disk", `${diskGb} GB free in ${dir}`, "");
  let nix = "";
  for (const candidate of ["nix", "/nix/var/nix/profiles/default/bin/nix"]) {
    if (candidate === "nix") { const found = which("nix"); if (found) { nix = found; break; } }
    else if (exists(candidate)) { nix = candidate; break; }
  }
  if (nix) row("Nix", run(nix, ["--version"]).split("\n")[0] ?? "", "optional fallback");
  else row("Nix", "not installed", "not required");
  const runtimeBins = ["qemu-system-x86_64", "qemu-img", "vde_switch", "vde_plug2tap", "swtpm"];
  const missingRuntime = runtimeBins.filter((b) => !which(b));
  const ovmfPath = ovmfCandidates.find((p) => exists(p)) ?? "";
  if (!ovmfPath) missingRuntime.push("OVMF");
  if (missingRuntime.length === 0) row("runtime", "QEMU, VDE, swtpm, OVMF", "ok");
  else if (nix) row("runtime", missingRuntime.join(", "), "will fetch missing tools via nixpkgs");
  else row("runtime", missingRuntime.join(", "), "install packages or install Nix");
  let mdnsHost = "";
  if (run("ps", ["-e", "-o", "comm="]).split("\n").some((c) => c.trim() === "avahi-daemon")) mdnsHost = "avahi";
  else { const st = spawnSync("resolvectl", ["status"], { encoding: "utf8" }); if (st.status === 0 && (st.stdout ?? "").includes("+mDNS")) mdnsHost = "resolved"; }
  let mdnsNss = false;
  try { mdnsNss = /^hosts:.*?[\t ](mdns[46]?(_minimal)?|resolve)([\t ]|$)/m.test(readFileSync("/etc/nsswitch.conf", "utf8")); } catch {}
  let suCmd = env.LOSOS_DEMO_SU ?? "";
  if (!suCmd) {
    if (run("id", ["-u"]) === "0") suCmd = "none";
    else for (const c of ["sudo", "doas", "run0"]) if (run("which", [c])) { suCmd = c; break; }
  }
  if (mdnsHost === "avahi" && mdnsNss) row("mDNS", "avahi-daemon, nss-mdns", "ok");
  else if (mdnsHost === "resolved" && mdnsNss) row("mDNS", "systemd-resolved", "ok");
  else if (mdnsHost === "avahi") row("mDNS", "avahi-daemon, no nss-mdns", "programs here do not ask it for .local names");
  else if (mdnsHost === "resolved") row("mDNS", "systemd-resolved, no nss-resolve", "programs here do not ask it for .local names");
  else row("mDNS", "none", "the boxes' .local names stay inside the VMs' network");
  say("");
  // ── Release and size ──────────────────────────────────────────────────────
  const release = await fetchRelease(tag || undefined);
  const releaseTag = typeof release.tag_name === "string" ? release.tag_name : "";
  const htmlUrl = typeof release.html_url === "string" ? release.html_url : "";
  let fullOk = true, whyNotFull = "";
  if (!kvm) { fullOk = false; whyNotFull = "no KVM (installing two boxes in software takes hours)"; }
  if (memGib < 14) whyNotFull = `${whyNotFull ? `${whyNotFull}; ` : ""}${memGib} GiB of memory, 14 needed`;
  if (diskGb < 60) whyNotFull = `${whyNotFull ? `${whyNotFull}; ` : ""}60 GB of free disk needed`;
  let lightOk = true;
  if (memGib < 6) { lightOk = false; say(`Only ${memGib} GiB of memory: the light demo needs 6.`); }
  if (diskGb < 15) { lightOk = false; say(`Only ${diskGb} GB of free disk: the light demo needs 15.`); }
  if (mode === "auto") {
    if (fullOk) mode = "full"; else if (lightOk) { mode = "light"; say(`Light demo: ${whyNotFull}.`); } else die("this machine is too small for either demo");
  } else if (mode === "full" && !fullOk) say(`Full demo asked for, though: ${whyNotFull}. Carrying on.`);
  else if (mode === "light" && !lightOk) say("Light demo asked for on a machine below its needs. Carrying on.");
  else if (mode !== "full" && mode !== "light") die(`LOSOS_DEMO_MODE is full, light or auto, not ${mode}`);
  const selected = resolveReleaseAssets(release, mode);
  if (!selected.ok) die(selected.error);
  say(`Release: ${releaseTag}${htmlUrl ? ` (${htmlUrl})` : ""}`);
  for (const asset of selected.assets) {
    const size = asset.size > 0 ? ` (${Math.round(asset.size / 1048576)} MiB)` : "";
    say(`  asset      ${asset.name}${size}${asset.sha256Url ? " + .sha256" : ""}`);
  }
  say("");
  if (hostMdns && !mdnsHost) {
    say("--host-mdns needs an mDNS responder here: install Avahi and nss-mdns, or turn");
    say("on MulticastDNS in systemd-resolved. Carrying on without it."); hostMdns = false;
  } else if (hostMdns && !suCmd) {
    say("--host-mdns makes one network device as root, through sudo, doas or run0,");
    say("and none of them is here. Carrying on without it."); hostMdns = false;
  } else if (!hostMdns && mdnsHost && mdnsNss && suCmd) {
    say("To open the boxes as http://<name>.local/ from this machine, add --host-mdns");
    if (suCmd !== "none") say(`(it asks ${suCmd} once, to make one network device).`);
  }
  const boxMem = memGib >= 24 ? 8192 : 4096;
  // ── Stage two ───────────────────────────────────────────────────────────────
  const stamp = new Date().toISOString().replace(/\.\d+Z$/, "Z").slice(0, 16) + "Z";
  const stage2Path = join(dir, "stage2.ts");
  const shebang = `#!/usr/bin/env bun
// LosOS box, edge, box demo: stage two, written by bootstrap.ts on ${stamp}
// for this machine. Run it again any time:
//
//   bun ${stage2Path}            download what is missing, then run the demo
//   bun ${stage2Path} download   only download the release images
//   bun ${stage2Path} build      alias for download
//   bun ${stage2Path} demo       same as run
//   bun ${stage2Path} down       stop the VMs and VDE switch (keeps disks/images)
//   bun ${stage2Path} host-mdns-off   remove the network device --host-mdns made
//   bun ${stage2Path} clean      stop everything and delete ${dir}
`;
  const body = `import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, createReadStream, createWriteStream, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
const config = __CONFIG__;
const tap = "vde-tap77";
const stateDir = join(config.dir, "state");
const imagesDir = join(config.dir, "images");
const lanSock = join(stateDir, "lan.sock");
function log(...parts) { process.stderr.write("\\x1b[1;36m[" + new Date().toTimeString().slice(0, 8) + "]\\x1b[0m " + parts.join(" ") + "\\n"); }
function die(message) { process.stderr.write("\\x1b[1;31merror:\\x1b[0m " + message + "\\n"); process.exit(1); }
function sleepFor(seconds) { if (seconds > 0) spawnSync("sleep", [String(seconds)], { stdio: "ignore" }); }
function readPid(path) { try { return Number(readFileSync(path, "utf8").trim()) || 0; } catch { return 0; } }
function alive(pid) { return Number.isInteger(pid) && pid > 0 && spawnSync("kill", ["-0", String(pid)], { stdio: "ignore" }).status === 0; }
function which(cmd) {
  const p = spawnSync("which", [cmd], { encoding: "utf8" });
  return p.status === 0 ? (p.stdout || "").trim().split("\\n")[0] || null : null;
}
function stopPid(pidFile) {
  const pid = readPid(pidFile);
  if (alive(pid)) { spawnSync("kill", [String(pid)], { stdio: "ignore" }); sleepFor(1); }
  rmSync(pidFile, { force: true });
}
// ── Runtime tools: system first, nixpkgs only for one missing tool ───────────
const nixBin = config.nix || which("nix") || "";
const nixExtra = config.nixArgs ? config.nixArgs.trim().split(/\\s+/).filter(Boolean) : [];
const pulled = new Map();
const missing = new Set();
function pull(attr) {
  if (!nixBin) return ""; if (pulled.has(attr)) return pulled.get(attr);
  const p = spawnSync(nixBin, ["--extra-experimental-features", "nix-command flakes", ...nixExtra, "build", "--no-link", "--print-out-paths", "nixpkgs#" + attr], { encoding: "utf8" });
  const out = p.status === 0 ? (p.stdout || "").trim() : ""; pulled.set(attr, out); return out;
}
const toolCache = new Map();
function findTool(cmd) {
  if (toolCache.has(cmd)) return toolCache.get(cmd);
  let found = which(cmd) || "";
  if (!found) {
    const attr = cmd === "vde_switch" || cmd === "vde_plug2tap" ? "vde2" : cmd === "swtpm" ? "swtpm" : "qemu";
    for (const line of pull(attr).split("\\n")) { const cand = join(line.trim(), "bin", cmd); if (line.trim() && existsSync(cand)) { found = cand; break; } }
  }
  toolCache.set(cmd, found); return found;
}
const ovmfPairs = [["/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_VARS_4M.fd"], ["/usr/share/OVMF/OVMF_CODE.fd", "/usr/share/OVMF/OVMF_VARS.fd"],
  ["/usr/share/edk2/x64/OVMF_CODE.fd", "/usr/share/edk2/x64/OVMF_VARS.fd"], ["/usr/share/edk2-ovmf/x64/OVMF_CODE.fd", "/usr/share/edk2-ovmf/x64/OVMF_VARS.fd"], ["/usr/share/qemu/OVMF.fd", ""]];
function scanOvmf(roots) {
  let code = "", vars = "";
  for (const root of roots) {
    const pending = [root];
    while (pending.length) {
      const dir = pending.pop();
      let entries = []; try { entries = readdirSync(dir, { withFileTypes: true }); } catch { continue; }
      for (const entry of entries) { const path = join(dir, entry.name); if (entry.isDirectory()) pending.push(path); else if (!code && /^OVMF_CODE.*\\.fd$/.test(entry.name)) code = path; else if (!vars && /^OVMF_VARS.*\\.fd$/.test(entry.name)) vars = path; }
    }
  }
  return { code, vars };
}
function findOvmf() {
  for (const [code, vars] of ovmfPairs) if (existsSync(code)) return { code, vars: vars && existsSync(vars) ? vars : "" };
  const out = pull("OVMF");
  if (out) { const pair = scanOvmf(out.split("\\n").map((s) => s.trim()).filter(Boolean)); if (pair.code) return pair; }
  return { code: "", vars: "" };
}
function requireRuntime() {
  const needed = [["qemu-system-x86_64", "qemu"], ["qemu-img", "qemu"], ["vde_switch", "vde2"], ["vde_plug2tap", "vde2"]];
  if (config.mode === "full") needed.push(["swtpm", "swtpm"]); const tools = {};
  for (const [cmd, pkg] of needed) { const found = findTool(cmd); if (!found) missing.add(pkg + " (" + cmd + ")"); tools[cmd] = found; }
  const ovmf = findOvmf(); if (!ovmf.code) missing.add("edk2-ovmf (OVMF_CODE_4M.fd)");
  if (missing.size) die("missing runtime tools: " + [...missing].join(", ") + ". Install the packages (qemu, vde2, swtpm if full, edk2-ovmf/ovmf) or install Nix so this script can fetch only the missing tool from nixpkgs.");
  return { ...tools, ovmf };
}
// ── Downloads: aria2c if present, else curl, else fetch; cached and verified ──
let chosenDownloader = null;
function chooseDownloader() {
  if (chosenDownloader) return chosenDownloader;
  const aria = which("aria2c");
  if (aria) return (chosenDownloader = { kind: "aria2c", bin: aria, note: "" });
  const curl = which("curl"), note = "aria2c is missing; install aria2 for faster parallel downloads.";
  return (chosenDownloader = curl ? { kind: "curl", bin: curl, note: note + " Falling back to curl." } : { kind: "fetch", bin: "", note: note + " Falling back to fetch()." });
}
function buildAria2Args(url, destDir, filename) { return ["-x", "16", "-s", "16", "-k", "1M", "--continue=true", "--auto-file-renaming=false", "--allow-overwrite=true", "--summary-interval=5", "-d", destDir, "-o", filename, url]; }
async function sha256File(path) { const hash = createHash("sha256"); for await (const chunk of createReadStream(path)) hash.update(chunk); return hash.digest("hex"); }
async function sidecarSha(asset, dest) {
  if (asset.sha256Url) {
    try {
      const response = await fetch(asset.sha256Url, { headers: { "User-Agent": "losos-demo" } });
      if (response.ok) { const text = await response.text(); const match = text.match(/[0-9a-fA-F]{64}/); if (match) { writeFileSync(dest + ".sha256", text); return match[0].toLowerCase(); } }
    } catch {
      // sidecar unavailable; fall through to a cached sidecar, if any
    }
  }
  const local = dest + ".sha256";
  if (existsSync(local)) { try { const match = readFileSync(local, "utf8").match(/[0-9a-fA-F]{64}/); if (match) return match[0].toLowerCase(); } catch {} }
  return "";
}
async function download(url, dest, filename) {
  const downloader = chooseDownloader();
  if (downloader.note) log(downloader.note);
  if (downloader.kind === "aria2c") {
    if (spawnSync(downloader.bin, buildAria2Args(url, dirname(dest), filename), { stdio: "inherit" }).status !== 0) die("aria2c failed for " + filename);
  } else if (downloader.kind === "curl") {
    if (spawnSync(downloader.bin, ["-fSL", "-C", "-", "-o", dest, url], { stdio: "inherit" }).status !== 0) die("curl failed for " + filename);
  } else {
    const response = await fetch(url, { headers: { "User-Agent": "losos-demo" } });
    if (!response.ok || !response.body) die("download " + filename + " answered HTTP " + response.status);
    await pipeline(Readable.fromWeb(response.body), createWriteStream(dest));
  }
}
async function ensureAsset(asset) {
  mkdirSync(imagesDir, { recursive: true });
  const dest = join(imagesDir, asset.name);
  const expectedSha = await sidecarSha(asset, dest);
  if (existsSync(dest)) {
    const size = statSync(dest).size;
    if (expectedSha && (await sha256File(dest)) !== expectedSha) { log(asset.name + " failed its cached checksum; downloading again"); rmSync(dest, { force: true }); }
    else if (expectedSha || (asset.size > 0 && size === asset.size)) { log("cached " + asset.name); return dest; }
    else { log(asset.name + " has the wrong size; downloading again"); rmSync(dest, { force: true }); }
  }
  log("downloading " + asset.name + (asset.size > 0 ? " (" + Math.round(asset.size / 1048576) + " MiB)" : ""));
  await download(asset.url, dest, asset.name);
  if (expectedSha) {
    const got = await sha256File(dest);
    if (got !== expectedSha) { rmSync(dest, { force: true }); die("SHA-256 mismatch for " + asset.name + ": expected " + expectedSha + ", got " + got); }
  } else if (asset.size > 0) {
    const got = statSync(dest).size;
    if (got !== asset.size) die("size mismatch for " + asset.name + ": expected " + asset.size + ", got " + got);
  }
  log("ready " + asset.name);
  return dest;
}
async function downloadAssets() { return Promise.all(config.assets.map((asset) => ensureAsset(asset))); }
function assetPath(role) {
  const asset = config.assets.find((a) => a.role === role);
  if (!asset) die("release " + config.tag + " has no " + role + " asset");
  return join(imagesDir, asset.name);
}
// ── VDE LAN and VMs ───────────────────────────────────────────────────────────
function startLan(tools) {
  mkdirSync(stateDir, { recursive: true });
  if (alive(readPid(join(stateDir, "vde.pid")))) return;
  rmSync(lanSock, { recursive: true, force: true });
  if (spawnSync(tools["vde_switch"], ["-s", lanSock, "-d", "-p", join(stateDir, "vde.pid"), "-M", join(stateDir, "vde.mgmt")], { stdio: "inherit" }).status !== 0) die("could not start vde_switch");
}
function ovmfArgs(tools, name) {
  if (!tools.ovmf.vars) return ["-bios", tools.ovmf.code];
  const vars = join(stateDir, name + "-efivars.fd");
  if (!existsSync(vars)) copyFileSync(tools.ovmf.vars, vars);
  return ["-drive", "if=pflash,format=raw,unit=0,readonly=on,file=" + tools.ovmf.code, "-drive", "if=pflash,format=raw,unit=1,file=" + vars];
}
function baseArgs(name, mem) {
  return ["-name", name, "-machine", config.kvm ? "q35,accel=kvm" : "q35,accel=tcg", "-cpu", config.kvm ? "host" : "max", "-smp", "2", "-m", String(mem), "-device", "virtio-rng-pci"];
}
function daemonArgs(name) {
  return ["-display", "none", "-serial", "file:" + join(stateDir, name + ".log"), "-qmp", "unix:" + join(stateDir, name + ".qmp") + ",server,nowait", "-daemonize", "-pidfile", join(stateDir, name + ".pid")];
}
function overlay(tools, base, dest) {
  if (existsSync(dest)) return dest;
  const p = spawnSync(tools["qemu-img"], ["create", "-f", "qcow2", "-F", "qcow2", "-b", resolve(base), dest], { encoding: "utf8" });
  if (p.status !== 0) die("qemu-img create failed: " + (p.stderr || "").trim());
  return dest;
}
function launch(tools, args, name) {
  const pidFile = join(stateDir, name + ".pid");
  if (alive(readPid(pidFile))) { log(name + " already running"); return; }
  rmSync(pidFile, { force: true });
  if (spawnSync(tools["qemu-system-x86_64"], [...args, ...daemonArgs(name)], { stdio: "inherit" }).status !== 0) die("could not start " + name);
  if (!alive(readPid(pidFile))) { printTail(join(stateDir, name + ".log"), 40); die(name + " exited right after starting; see " + join(stateDir, name + ".log")); }
}
function startEdge(tools) {
  const disk = overlay(tools, assetPath("edge-gateway"), join(stateDir, "edge.qcow2"));
  const nets = ["-netdev", "user,id=wan,hostfwd=tcp:127.0.0.1:18443-:8443,hostfwd=tcp:127.0.0.1:19443-:443", "-device", "virtio-net-pci,netdev=wan,mac=52:54:00:ed:9e:00",
    "-netdev", "vde,id=lan,sock=" + lanSock, "-device", "virtio-net-pci,netdev=lan,mac=52:54:00:ed:9e:01"];
  launch(tools, [...baseArgs("losos-edge", 2048), ...ovmfArgs(tools, "edge"), "-drive", "file=" + disk + ",if=virtio,format=qcow2,discard=unmap", ...nets], "edge");
  log("edge gateway: manage page forwarded to http://127.0.0.1:18443/manage/");
}
${buildSwtpmArgs.toString()}
${evaluateInstallPoll.toString()}
function printTail(path, count) { if (!existsSync(path)) return; try { log("last " + count + " lines of " + path + ":\\n" + readFileSync(path, "utf8").split("\\n").slice(-count).join("\\n")); } catch {} }
function startSwtpm(tools, n) {
  const tpmDir = join(stateDir, "tpm" + n), sock = join(tpmDir, "swtpm-sock"), pidFile = join(tpmDir, "swtpm.pid"), logFile = join(tpmDir, "swtpm.log");
  mkdirSync(tpmDir, { recursive: true });
  if (alive(readPid(pidFile)) && existsSync(sock)) return sock;
  stopPid(pidFile); rmSync(sock, { force: true }); rmSync(pidFile, { force: true });
  if (spawnSync(tools.swtpm, buildSwtpmArgs(tpmDir, sock, pidFile, logFile), { stdio: "inherit" }).status !== 0) { printTail(logFile, 40); die("could not start swtpm for box " + n); }
  for (let i = 0; i < 50; i++) {
    const pid = readPid(pidFile);
    if (existsSync(sock) && alive(pid)) return sock;
    if (pid > 0 && !alive(pid)) break;
    sleepFor(0.1);
  }
  printTail(logFile, 40);
  die("swtpm for box " + n + " did not start");
}
function waitInstall(n, name, disk) {
  const started = Date.now(), pidFile = join(stateDir, name + ".pid"), installerLog = join(stateDir, name + ".log"), tpmLog = join(stateDir, "tpm" + n, "swtpm.log");
  let lastSize = -1, quiet = 0, warned = false;
  log("box " + n + ": installer running unattended; watching " + disk);
  for (;;) {
    sleepFor(10);
    let size = 0;
    try { size = statSync(disk).size; } catch { size = 0; }
    if (size === lastSize) quiet++; else quiet = 0;
    lastSize = size;
    const elapsedMs = Date.now() - started;
    const result = evaluateInstallPoll({ alive: alive(readPid(pidFile)), diskBytes: size, quietPolls: quiet, elapsedMs });
    log("box " + n + ": installing, disk " + Math.round(size / 1048576) + " MiB");
    if (result === "done") return;
    if (result === "failed_exited_empty") {
      printTail(installerLog, 40); if (existsSync(tpmLog)) printTail(tpmLog, 40);
      die("box " + n + ": installer exited before writing the disk (disk " + Math.round(size / 1048576) + " MiB); see " + installerLog);
    }
    if (result === "failed_timeout") die("box " + n + ": installation did not finish in 150 minutes");
    if (!warned && elapsedMs >= 300000 && size < 64 * 1024 * 1024) { warned = true; log("box " + n + ": disk is still " + Math.round(size / 1048576) + " MiB after 5 minutes; see " + installerLog); }
  }
}
function boxNets(n) {
  return ["-netdev", "vde,id=lan,sock=" + lanSock, "-device", "virtio-net-pci,netdev=lan,mac=52:54:00:b0:1" + n + ":01",
    "-netdev", "user,id=host,hostfwd=tcp:127.0.0.1:" + (18080 + n) + "-:80", "-device", "virtio-net-pci,netdev=host,mac=52:54:00:b0:1" + n + ":02"];
}
function tpmArgs(tools, n) { const sock = startSwtpm(tools, n); return ["-chardev", "socket,id=chrtpm,path=" + sock, "-tpmdev", "emulator,id=tpm0,chardev=chrtpm", "-device", "tpm-tis,tpmdev=tpm0"]; }
function startBox(tools, n) {
  const name = "box" + n, disk = join(stateDir, name + ".qcow2");
  if (config.mode === "light") {
    overlay(tools, assetPath("demo-disk"), disk);
    launch(tools, [...baseArgs(name, config.boxMem), ...ovmfArgs(tools, name), "-drive", "file=" + disk + ",if=none,id=hd,format=qcow2,discard=unmap", "-device", "virtio-blk-pci,drive=hd,bootindex=0", ...boxNets(n)], name);
  } else {
    if (!existsSync(disk)) {
      const p = spawnSync(tools["qemu-img"], ["create", "-q", "-f", "qcow2", disk, "40G"], { encoding: "utf8" });
      if (p.status !== 0) die("qemu-img create failed for " + disk + ": " + (p.stderr || "").trim());
    }
    if (!existsSync(join(stateDir, name + "-installed"))) {
      const installerDrive = ["-drive", "file=" + disk + ",if=virtio,format=qcow2,discard=unmap", "-drive", "if=none,id=cd,format=raw,readonly=on,media=cdrom,file=" + assetPath("installer-iso"), "-device", "ide-cd,drive=cd,bootindex=0"];
      launch(tools, [...baseArgs(name, config.boxMem), ...ovmfArgs(tools, name), ...installerDrive, ...tpmArgs(tools, n), ...boxNets(n)], name);
      waitInstall(n, name, disk);
      stopPid(join(stateDir, name + ".pid"));
      rmSync(join(stateDir, name + ".qmp"), { force: true });
      writeFileSync(join(stateDir, name + "-installed"), new Date().toISOString() + "\\n");
    }
    const boxDrive = ["-drive", "file=" + disk + ",if=none,id=hd,format=qcow2,discard=unmap", "-device", "virtio-blk-pci,drive=hd,bootindex=0"];
    launch(tools, [...baseArgs(name, config.boxMem), ...ovmfArgs(tools, name), ...boxDrive, ...tpmArgs(tools, n), ...boxNets(n)], name);
  }
  log("box " + n + ": http://127.0.0.1:" + (18081 + n - 1) + "/");
}
// ── --host-mdns: one tap on the VDE LAN ───────────────────────────────────────
function asRoot(args) {
  return config.suCmd === "none"
    ? spawnSync(args[0], args.slice(1), { stdio: "inherit" }).status ?? 1
    : spawnSync(config.suCmd, args, { stdio: "inherit" }).status ?? 1;
}
function ipCmd() {
  const found = which("ip");
  if (found) return found;
  for (const line of pull("iproute2").split("\\n")) {
    const cand = join(line.trim(), "bin", "ip");
    if (line.trim() && existsSync(cand)) return cand;
  }
  return "";
}
function hostMdnsUp() {
  if (!config.hostMdns) return;
  const ip = ipCmd();
  if (!ip) die("--host-mdns needs the ip command (iproute2)");
  const addr = config.mode === "light" ? "192.168.77.254/24" : "10.77.0.254/24";
  const show = spawnSync(ip, ["-o", "-4", "addr", "show", "dev", tap], { encoding: "utf8" });
  if ((show.stdout || "").includes("inet " + addr + " ")) return;
  log("making " + tap + " at " + addr.split("/")[0] + " for this machine's mDNS");
  asRoot(["sh", "-c", "'" + ip + "' link show " + tap + " >/dev/null 2>&1 || '" + ip + "' tuntap add dev " + tap + " mode tap user " + process.getuid() + "\\n'" + ip + "' addr flush dev " + tap + " && '" + ip + "' addr add " + addr + " dev " + tap + " && '" + ip + "' link set " + tap + " up"]);
}
function hostMdnsPlug(tools) {
  if (!config.hostMdns) return;
  const pidFile = join(stateDir, "plug2tap.pid");
  if (alive(readPid(pidFile))) return;
  const child = spawn(tools["vde_plug2tap"], ["-s", lanSock, tap], { detached: true, stdio: "ignore" });
  child.unref();
  writeFileSync(pidFile, String(child.pid) + "\\n");
  if (config.mdnsHost !== "resolved") return;
  for (let i = 0; i < 120; i++) {
    try { if (readFileSync("/sys/class/net/" + tap + "/carrier", "utf8").trim() === "1") break; } catch { break; }
    sleepFor(1);
  }
  if (asRoot(["resolvectl", "mdns", tap, "yes"]) !== 0) log("run as root: resolvectl mdns " + tap + " yes");
}
function hostMdnsOff() {
  stopPid(join(stateDir, "plug2tap.pid"));
  if (!existsSync("/sys/class/net/" + tap)) return;
  const ip = ipCmd();
  if (ip && asRoot([ip, "link", "del", tap]) === 0) log("removed " + tap);
}
function down() {
  hostMdnsOff();
  for (const name of ["box1", "box2", "edge"]) stopPid(join(stateDir, name + ".pid"));
  for (const n of [1, 2]) stopPid(join(stateDir, "tpm" + n, "swtpm.pid"));
  stopPid(join(stateDir, "vde.pid"));
  log("down (disks and images kept in " + config.dir + ")");
}
function clean() {
  down();
  rmSync(config.dir, { recursive: true, force: true });
  log("deleted " + config.dir);
}
async function runDemo() {
  const tools = requireRuntime();
  await downloadAssets();
  mkdirSync(stateDir, { recursive: true });
  startLan(tools); startEdge(tools); startBox(tools, 1); startBox(tools, 2);
  hostMdnsUp(); hostMdnsPlug(tools);
  log("demo started in " + config.dir + "; stop with: bun " + process.argv[1] + " down");
}
async function main() {
  const cmd = process.argv[2] || "run";
  if (cmd === "download" || cmd === "build") await downloadAssets();
  else if (cmd === "demo" || cmd === "run") await runDemo();
  else if (cmd === "down") down();
  else if (cmd === "host-mdns-off") hostMdnsOff();
  else if (cmd === "clean") clean();
  else if (cmd === "-h" || cmd === "--help") console.log("usage: bun " + process.argv[1] + " [download|build|demo|run|down|host-mdns-off|clean]");
  else die("usage: bun " + process.argv[1] + " [download|build|demo|run|down|host-mdns-off|clean]");
}
main().catch((error) => die(error instanceof Error ? error.message : String(error)));
`;
  const stage2Config = { mode, tag: releaseTag, dir, kvm, boxMem, hostMdns, mdnsHost, suCmd, nix, nixArgs, assets: selected.assets };
  writeFileSync(stage2Path, shebang + body.replace("__CONFIG__", JSON.stringify(stage2Config)), { mode: 0o755 });
  say(`Wrote ${stage2Path} (${mode} demo, release ${releaseTag}).`);
  if (writeOnly) { say(`Run it with: bun ${stage2Path}`); process.exit(0); }
  say("");
  const child = spawn(process.execPath, [stage2Path], { stdio: "inherit" });
  child.on("exit", (code) => process.exit(code ?? 1));
}
if (import.meta.main) main().catch((e) => die(e instanceof Error ? e.message : String(e)));
