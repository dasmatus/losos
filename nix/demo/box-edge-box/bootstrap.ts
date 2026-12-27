#!/usr/bin/env bun
// LosOS box, edge, box demo: stage one.
//
//   curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/box-edge-box/bootstrap.ts | bun run -
//
// Surveys this machine, picks light (demo disk) or --full (ISO install), finds the
// release images, writes stage2 files + config.json to $LOSOS_DEMO_DIR, and runs it.
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { cpus, homedir } from "node:os";
import { join, resolve } from "node:path";
import { officialEdge, pickRelease, releaseEndpoint, resolveReleaseAssets, type Release, type ReleaseResult } from "./release.ts";

export { releaseEndpoint, resolveReleaseAssets, pickRelease, directUrl, buildAria2Args, buildSwtpmArgs, buildLanNetdev, officialEdge, buildEdgeArgs, buildSlowArgs, evaluateInstallPoll, selectDownloader } from "./release.ts";
export type { ResolvedAsset, ReleaseResult } from "./release.ts";

enum DemoDefault { Edge = "https://losos-edge.onrender.com", LanPort = "23456" }

class Bootstrap {
  private readonly env = process.env as Record<string, string | undefined>;
  private readonly argv = process.argv.slice(2);

  async main(): Promise<void> {
    const opts = this.options();
    this.say("LosOS box, edge, box demo\n\nThis machine:");
    const survey = this.survey(opts.dir);
    opts.dir = survey.dir;
    const mode = this.pickMode(opts.mode, survey.memGib, survey.diskGb, survey.kvm);
    const selected = await this.resolve(mode, opts.tag);
    this.say(`Official edge: ${opts.edge || "none"}`);
    this.say(`Release: ${selected.tag}${selected.htmlUrl ? ` (${selected.htmlUrl})` : ""}`);
    for (const asset of selected.assets) { const size = asset.size > 0 ? ` (${Math.round(asset.size / 1048576)} MiB)` : asset.url.includes("ghcr.io/v2/") ? " (about 5 GB, from the project's container registry)" : ""; this.say(`  asset      ${asset.name}${size}${asset.sha256Url ? " + .sha256" : ""}`); }
    this.say("");
    if (opts.hostMdns) this.say("--host-mdns tap bridging is not active with the built-in QEMU multicast socket LAN; use the http://127.0.0.1 forwards. VM-to-VM mDNS works automatically.");
    await this.writeStage2(opts, survey, mode, selected);
  }

  private options(): { mode: string; dir: string; tag: string; edge: string; writeOnly: boolean; hostMdns: boolean; lanPort: number } {
    let mode = this.env.LOSOS_DEMO_MODE ?? "auto", dir = this.env.LOSOS_DEMO_DIR ?? `${this.env.XDG_DATA_HOME ?? join(homedir(), ".local", "share")}/losos-demo`, tag = this.env.LOSOS_RELEASE_TAG ?? "", edge = this.env.LOSOS_DEMO_EDGE ?? "", writeOnly = false, hostMdns = this.env.LOSOS_DEMO_HOST_MDNS === "1";
    const lanPort = this.env.LOSOS_LAN_PORT ? Number.parseInt(this.env.LOSOS_LAN_PORT, 10) : Number(DemoDefault.LanPort);
    if (!Number.isInteger(lanPort) || lanPort < 1024 || lanPort > 65535) this.die(`LOSOS_LAN_PORT must be an integer in 1024..65535, not ${this.env.LOSOS_LAN_PORT}`);
    for (let i = 0; i < this.argv.length; i++) { const a = this.argv[i];
      if (a === "--full") mode = "full"; else if (a === "--light") mode = "light"; else if (a === "--pause" || a === "--pull") continue; else if (a === "--host-mdns") hostMdns = true; else if (a === "--write-only") writeOnly = true;
      else if (a === "--dir") { if (i + 1 >= this.argv.length) this.die("--dir needs a folder"); dir = this.argv[++i]; }
      else if (a === "--tag" || a === "--edge") { if (i + 1 >= this.argv.length) this.die(a === "--tag" ? "--tag needs a release tag" : "--edge needs an address, or none"); if (a === "--tag") tag = this.argv[++i]; else edge = this.argv[++i]; }
      else if (a === "-h" || a === "--help") { console.log(readFileSync(resolve(process.argv[1] ?? import.meta.path), "utf8").split("\n").slice(1, 22).map((line) => line.replace(/^\/\/ ?/, "")).join("\n")); process.exit(0); }
      else this.die(`unknown option ${a} (try --help)`);
    }
    return { mode, dir, tag, edge: officialEdge(edge || undefined), writeOnly, hostMdns, lanPort };
  }

  private survey(dir: string): { dir: string; kvm: boolean; memGib: number; diskGb: number; nix: string; suCmd: string } {
    const run = (cmd: string, args: string[]) => spawnSync(cmd, args, { encoding: "utf8" }).stdout?.trim() ?? "";
    const exists = (path: string) => spawnSync("test", ["-e", path]).status === 0;
    const osType = run("uname", ["-s"]), uarch = run("uname", ["-m"]);
    if (osType !== "Linux") this.die(`the demo runs its VMs on Linux; this is ${osType || "unknown"}`);
    if (uarch !== "x86_64") this.die(`LosOS is built for x86_64; this machine is ${uarch}`);
    this.row("system", `${osType} ${uarch}`, "ok");
    const kvmNode = "/dev/kvm", kvm = spawnSync("test", ["-r", kvmNode]).status === 0 && spawnSync("test", ["-w", kvmNode]).status === 0;
    this.row("KVM", kvm ? "/dev/kvm" : exists(kvmNode) ? "/dev/kvm is there, not usable" : "none", kvm ? "ok" : exists(kvmNode) ? "add yourself to the kvm group for a fast demo" : "the VMs run in software emulation");
    this.row("processors", String(Math.max(1, cpus().length)), "");
    const memInfo = readFileSync("/proc/meminfo", "utf8"), memKb = (name: string) => Number(memInfo.match(new RegExp(`^${name}:\\s+(\\d+) kB`, "m"))?.[1] ?? 0);
    const memGib = Math.floor(memKb("MemTotal") / 1048576), availGib = Math.floor(memKb("MemAvailable") / 1048576);
    this.row("memory", `${memGib} GiB, ${availGib} GiB free`, "");
    mkdirSync(dir, { recursive: true }); dir = resolve(dir);
    const df = spawnSync("df", ["-Pk", dir], { encoding: "utf8" }); const free = Number((df.stdout?.split("\n")[1] ?? "").split(/\s+/)[3]);
    const diskGb = Number.isFinite(free) ? Math.floor(free / 1e6) : 0; this.row("disk", `${diskGb} GB free in ${dir}`, "");
    let nix = ""; for (const candidate of ["nix", "/nix/var/nix/profiles/default/bin/nix"]) { if (candidate === "nix") { const found = this.which("nix"); if (found) { nix = found; break; } } else if (exists(candidate)) { nix = candidate; break; } }
    this.row("Nix", nix ? (run(nix, ["--version"]).split("\n")[0] ?? "") : "not installed", nix ? "optional fallback" : "not required");
    const missing = ["qemu-system-x86_64", "qemu-img", "swtpm"].filter((b) => !this.which(b));
    const ovmf = ["/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_CODE.fd", "/usr/share/edk2/x64/OVMF_CODE.fd", "/usr/share/edk2-ovmf/x64/OVMF_CODE.fd", "/usr/share/qemu/OVMF.fd"].find((p) => exists(p));
    if (!ovmf) missing.push("OVMF"); this.row("runtime", missing.length === 0 ? "QEMU, swtpm, OVMF" : missing.join(", "), missing.length === 0 ? "ok" : nix ? "will fetch missing tools via nixpkgs" : "install packages or install Nix");
    let suCmd = this.env.LOSOS_DEMO_SU ?? ""; if (!suCmd) { if (run("id", ["-u"]) === "0") suCmd = "none"; else for (const c of ["sudo", "doas", "run0"]) if (run("which", [c])) { suCmd = c; break; } }
    this.say(""); return { dir, kvm, memGib, diskGb, nix, suCmd };
  }

  private pickMode(mode: string, memGib: number, diskGb: number, kvm: boolean): "full" | "light" {
    let fullOk = true, whyNotFull = "";
    if (!kvm) { fullOk = false; whyNotFull = "no KVM (installing two boxes in software takes hours)"; }
    if (memGib < 14) whyNotFull = `${whyNotFull ? `${whyNotFull}; ` : ""}${memGib} GiB of memory, 14 needed`;
    if (diskGb < 60) whyNotFull = `${whyNotFull ? `${whyNotFull}; ` : ""}60 GB of free disk needed`;
    let lightOk = true; if (memGib < 6) { lightOk = false; this.say(`Only ${memGib} GiB of memory: the light demo needs 6.`); } if (diskGb < 15) { lightOk = false; this.say(`Only ${diskGb} GB of free disk: the light demo needs 15.`); }
    if (mode === "auto") { if (lightOk) return "light"; this.die("this machine is too small for the demo"); }
    if (mode === "full") { if (!fullOk) this.say(`Full demo asked for, though: ${whyNotFull}. Carrying on.`); return "full"; }
    if (mode === "light") { if (!lightOk) this.say("Light demo asked for on a machine below its needs. Carrying on."); return "light"; }
    this.die(`LOSOS_DEMO_MODE is full, light or auto, not ${mode}`);
  }

  private async resolve(mode: "full" | "light", tag: string): Promise<Extract<ReleaseResult, { ok: true }>> {
    const endpoint = releaseEndpoint(tag); let response: Response;
    try { response = await fetch(endpoint, { headers: { "User-Agent": "losos-demo", "Accept": "application/vnd.github+json" } }); } catch (error) { this.die(`could not reach GitHub at ${endpoint} (${(error as Error).message})`); }
    if (response.status === 404 && tag) this.die(`GitHub release tag "${tag}" returned HTTP 404 at ${endpoint}`); if (!response.ok) this.die(`GitHub ${endpoint} answered HTTP ${response.status}`);
    let release: Release; try { release = tag ? ((await response.json()) as Release) : pickRelease((await response.json()) as Release[], mode); } catch { this.die(`GitHub ${endpoint} returned invalid JSON`); }
    const selected = resolveReleaseAssets(release, mode); if (!selected.ok) this.die(selected.error); return selected;
  }

  private async writeStage2(opts: { dir: string; writeOnly: boolean; edge: string; hostMdns: boolean; lanPort: number }, survey: { kvm: boolean; memGib: number; nix: string; suCmd: string }, mode: "full" | "light", selected: Extract<ReleaseResult, { ok: true }>): Promise<void> {
    const boxMem = survey.memGib >= 24 ? 8192 : 4096;
    const config = { mode, tag: selected.tag, dir: opts.dir, kvm: survey.kvm, boxMem, hostMdns: opts.hostMdns, mdnsHost: "", suCmd: survey.suCmd, nix: survey.nix, nixArgs: this.env.LOSOS_NIX_ARGS ?? "", lanPort: opts.lanPort, assets: selected.assets, officialEdge: opts.edge };
    for (const name of ["stage2.ts", "stage2-machine.ts", "stage2-images.ts", "stage2-vm.ts", "release.ts"]) await this.copyFile(name, opts.dir);
    await this.copyFile("lan-dhcp.ts", opts.dir, "../lan-dhcp.ts");
    writeFileSync(join(opts.dir, "config.json"), JSON.stringify(config, null, 2) + "\n");
    const stage2Path = join(opts.dir, "stage2.ts");
    this.say(`Wrote ${stage2Path} (${mode} demo, release ${selected.tag}).`);
    if (opts.writeOnly) { this.say(`Run it with: bun ${stage2Path}`); process.exit(0); }
    this.say(""); const child = spawn(process.execPath, [stage2Path], { stdio: "inherit" }); child.on("exit", (code) => process.exit(code ?? 1));
  }

  private async copyFile(name: string, dir: string, rel = name): Promise<void> {
    const local = Bun.file(join(import.meta.dir, rel)), remote = "https://raw.githubusercontent.com/dasmatus/losos/main/nix/demo/" + (rel.startsWith("../") ? rel.slice(3) : "box-edge-box/" + rel);
    const source = await local.exists() ? local : await fetch(remote);
    if (source instanceof Response && !source.ok) this.die(`could not fetch ${name} (HTTP ${source.status})`);
    const text = await source.text(); writeFileSync(join(dir, name), text, { mode: name.endsWith(".ts") ? 0o755 : 0o644 });
  }

  private say(...lines: string[]): void { console.log(...lines); }
  private die(message: string): never { process.stderr.write(`losos-demo: ${message}\n`); process.exit(1); }
  private row(label: string, value: string, note: string = ""): void { this.say(`  ${label.padEnd(10)} ${value.padEnd(34)} ${note}`); }
  private which(cmd: string): string | null { const p = spawnSync("which", [cmd], { encoding: "utf8" }); const out = p.status === 0 ? (p.stdout ?? "").trim().split("\n")[0] ?? "" : ""; return out || null; }
}

if (import.meta.main) new Bootstrap().main().catch((e) => { process.stderr.write(`losos-demo: ${e instanceof Error ? e.message : String(e)}\n`); process.exit(1); });
