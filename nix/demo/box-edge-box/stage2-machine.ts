import { spawn, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { createReadStream, createWriteStream, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { buildAria2Args, buildEdgeArgs, buildLanNetdev, buildSlowArgs, buildSwtpmArgs, directUrl, evaluateInstallPoll, selectDownloader, type ResolvedAsset } from "./release.ts";

export type Stage2Config = { mode: "full" | "light"; tag: string; dir: string; kvm: boolean; boxMem: number; hostMdns: boolean; mdnsHost: string; suCmd: string; nix: string; nixArgs: string; lanPort: number; assets: ResolvedAsset[]; officialEdge: string };

export class DemoLog {
  static say(...parts: string[]): void { process.stderr.write("\x1b[1;36m[" + new Date().toTimeString().slice(0, 8) + "]\x1b[0m " + parts.join(" ") + "\n"); }
  static die(message: string): never { process.stderr.write("\x1b[1;31merror:\x1b[0m " + message + "\n"); process.exit(1); }
  static tail(path: string, count: number): void { if (!existsSync(path)) return; try { DemoLog.say("last " + count + " lines of " + path + ":\n" + readFileSync(path, "utf8").split("\n").slice(-count).join("\n")); } catch {} }
}

export class DemoFiles {
  static sleep(seconds: number): void { if (seconds > 0) spawnSync("sleep", [String(seconds)], { stdio: "ignore" }); }
  static readPid(path: string): number { try { return Number(readFileSync(path, "utf8").trim()) || 0; } catch { return 0; } }
  static alive(pid: number): boolean { return Number.isInteger(pid) && pid > 0 && spawnSync("kill", ["-0", String(pid)], { stdio: "ignore" }).status === 0; }
  static which(cmd: string): string | null { const p = spawnSync("which", [cmd], { encoding: "utf8" }); return p.status === 0 ? (p.stdout || "").trim().split("\n")[0] || null : null; }
  static stopPid(pidFile: string): void { const pid = DemoFiles.readPid(pidFile); if (DemoFiles.alive(pid)) { spawnSync("kill", [String(pid)], { stdio: "ignore" }); DemoFiles.sleep(1); } rmSync(pidFile, { force: true }); }
  static async sha256(path: string): Promise<string> { const hash = createHash("sha256"); for await (const chunk of createReadStream(path)) hash.update(chunk); return hash.digest("hex"); }
}

export class ToolFinder {
  private readonly pulled = new Map<string, string>();
  private readonly cache = new Map<string, string>();
  private readonly missing = new Set<string>();
  constructor(private readonly cfg: Stage2Config) {}

  find(cmd: string): string {
    if (this.cache.has(cmd)) return this.cache.get(cmd) ?? "";
    let found = DemoFiles.which(cmd) || "";
    if (!found) { const attr = cmd === "swtpm" ? "swtpm" : "qemu"; for (const line of this.pull(attr).split("\n")) { const cand = join(line.trim(), "bin", cmd); if (line.trim() && existsSync(cand)) { found = cand; break; } } }
    this.cache.set(cmd, found); return found;
  }

  ovmf(): { code: string; vars: string } {
    const pairs = [["/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_VARS_4M.fd"], ["/usr/share/OVMF/OVMF_CODE.fd", "/usr/share/OVMF/OVMF_VARS.fd"], ["/usr/share/edk2/x64/OVMF_CODE.fd", "/usr/share/edk2/x64/OVMF_VARS.fd"], ["/usr/share/edk2-ovmf/x64/OVMF_CODE.fd", "/usr/share/edk2-ovmf/x64/OVMF_VARS.fd"], ["/usr/share/qemu/OVMF.fd", ""]];
    for (const [code, vars] of pairs) if (existsSync(code)) return { code, vars: vars && existsSync(vars) ? vars : "" };
    const out = this.pull("OVMF.fd"); if (out) { const pair = this.scanOvmf(out.split("\n").map((s) => s.trim()).filter(Boolean)); if (pair.code) return pair; }
    return { code: "", vars: "" };
  }

  require(): { qemu: string; img: string; swtpm: string; ovmf: { code: string; vars: string } } {
    const qemu = this.find("qemu-system-x86_64"), img = this.find("qemu-img"), swtpm = this.cfg.mode === "full" ? this.find("swtpm") : "";
    if (!qemu) this.missing.add("qemu (qemu-system-x86_64)"); if (!img) this.missing.add("qemu (qemu-img)"); if (this.cfg.mode === "full" && !swtpm) this.missing.add("swtpm (swtpm)");
    const ovmf = this.ovmf(); if (!ovmf.code) this.missing.add("edk2-ovmf (OVMF_CODE_4M.fd)");
    if (this.missing.size) DemoLog.die("missing runtime tools: " + [...this.missing].join(", ") + ". Install the packages (qemu, swtpm if full, edk2-ovmf/ovmf) or install Nix so this script can fetch only the missing tool from nixpkgs.");
    return { qemu, img, swtpm, ovmf };
  }

  private pull(attr: string): string {
    const nixBin = this.cfg.nix || DemoFiles.which("nix") || ""; if (!nixBin) return ""; if (this.pulled.has(attr)) return this.pulled.get(attr) ?? "";
    const extra = this.cfg.nixArgs ? this.cfg.nixArgs.trim().split(/\s+/).filter(Boolean) : [];
    const p = spawnSync(nixBin, ["--extra-experimental-features", "nix-command flakes", ...extra, "build", "--no-link", "--print-out-paths", "nixpkgs#" + attr], { encoding: "utf8" });
    const out = p.status === 0 ? (p.stdout || "").trim() : ""; this.pulled.set(attr, out); return out;
  }

  private scanOvmf(roots: string[]): { code: string; vars: string } {
    let code = "", vars = "";
    for (const root of roots) { const pending = [root]; while (pending.length) { const dir = pending.pop() as string; let entries: import("node:fs").Dirent[] = []; try { entries = readdirSync(dir, { withFileTypes: true }); } catch { continue; }
      for (const entry of entries) { const path = join(dir, entry.name); if (entry.isDirectory()) pending.push(path); else if (!code && /^OVMF_CODE.*\.fd$/.test(entry.name)) code = path; else if (!vars && /^OVMF_VARS.*\.fd$/.test(entry.name)) vars = path; } } }
    return { code, vars };
  }
}
