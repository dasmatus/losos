import { spawnSync } from "node:child_process";
import { createWriteStream, existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { Readable } from "node:stream";
import { pipeline } from "node:stream/promises";
import { buildAria2Args, directUrl, selectDownloader, type ResolvedAsset } from "./release.ts";
import { DemoFiles, DemoLog, type Stage2Config } from "./stage2-machine.ts";

export type Tools = { qemu: string; img: string; swtpm: string; ovmf: { code: string; vars: string } };

export class ImageStore {
  private readonly imagesDir: string;
  constructor(private readonly cfg: Stage2Config, private readonly tools: Tools) { this.imagesDir = join(cfg.dir, "images"); }

  async downloadAll(): Promise<void> { await Promise.all(this.cfg.assets.map((asset) => this.ensure(asset))); for (const asset of this.cfg.assets) await this.prepareBoxImage(asset); }

  path(role: string): string {
    const asset = this.cfg.assets.find((a) => a.role === role);
    if (!asset) DemoLog.die("release " + this.cfg.tag + " has no " + role + " asset");
    return join(this.imagesDir, (asset as ResolvedAsset).name);
  }

  private async ensure(asset: ResolvedAsset): Promise<string> {
    mkdirSync(this.imagesDir, { recursive: true });
    const dest = join(this.imagesDir, asset.name), prepared = dest + ".sha256.resized", mark = dest + ".min-size";
    if (asset.role === "demo-disk" && existsSync(dest) && existsSync(prepared) && existsSync(mark)) {
      const want = readFileSync(prepared, "utf8").match(/[0-9a-fA-F]{64}/);
      if (want && (await DemoFiles.sha256(dest)) === want[0].toLowerCase()) { DemoLog.say("cached " + asset.name + " (resized)"); return dest; }
    }
    const expectedSha = await this.sidecarSha(asset, dest);
    if (existsSync(dest)) {
      const size = statSync(dest).size;
      if (expectedSha && (await DemoFiles.sha256(dest)) !== expectedSha) { DemoLog.say(asset.name + " failed its cached checksum; downloading again"); this.drop(dest, prepared, mark); }
      else if (expectedSha || (asset.size > 0 && size === asset.size)) { DemoLog.say("cached " + asset.name); return dest; }
      else { DemoLog.say(asset.name + " has the wrong size; downloading again"); this.drop(dest, prepared, mark); }
    } else { this.drop(prepared, mark); }
    DemoLog.say("downloading " + asset.name + (asset.size > 0 ? " (" + Math.round(asset.size / 1048576) + " MiB)" : ""));
    await this.download(asset, dest, expectedSha);
    if (expectedSha) { const got = await DemoFiles.sha256(dest); if (got !== expectedSha) { rmSync(dest, { force: true }); DemoLog.die("SHA-256 mismatch for " + asset.name + ": expected " + expectedSha + ", got " + got); } }
    else if (asset.size > 0) { const got = statSync(dest).size; if (got !== asset.size) DemoLog.die("size mismatch for " + asset.name + ": expected " + asset.size + ", got " + got); }
    DemoLog.say("ready " + asset.name);
    return dest;
  }

  private async prepareBoxImage(asset: ResolvedAsset): Promise<void> {
    if (asset.role !== "demo-disk") return;
    const dest = join(this.imagesDir, asset.name), mark = dest + ".min-size", want = "50G", min = 50 * 1024 * 1024 * 1024;
    const info = spawnSync(this.tools.img, ["info", "--output=json", dest], { encoding: "utf8" });
    if (info.status !== 0) DemoLog.die("qemu-img info failed for " + dest + ": " + (info.stderr || "").trim());
    const virtual = (JSON.parse(info.stdout || "{}")["virtual-size"] as number) || 0;
    if (virtual < min) {
      DemoLog.say("resizing " + asset.name + " to " + want + " minimum (was " + Math.round(virtual / 1073741824) + " GiB virtual)");
      const p = spawnSync(this.tools.img, ["resize", dest, want], { stdio: "inherit" });
      if (p.status !== 0) DemoLog.die("qemu-img resize failed for " + dest);
    }
    const hash = await DemoFiles.sha256(dest);
    writeFileSync(mark, want + "\n");
    writeFileSync(dest + ".sha256.resized", hash + "  " + asset.name + "\n");
    DemoLog.say("box image ready: " + asset.name + " (>= " + want + ", sha256 " + hash + ")");
  }

  private async sidecarSha(asset: ResolvedAsset, dest: string): Promise<string> {
    if (asset.sha256Url) { try { const response = await fetch(asset.sha256Url, { headers: { "User-Agent": "losos-demo" } }); if (response.ok) { const text = await response.text(); const match = text.match(/[0-9a-fA-F]{64}/); if (match) { writeFileSync(dest + ".sha256", text); return match[0].toLowerCase(); } } } catch { /* sidecar unavailable */ } }
    const local = dest + ".sha256";
    if (existsSync(local)) { try { const match = readFileSync(local, "utf8").match(/[0-9a-fA-F]{64}/); if (match) return match[0].toLowerCase(); } catch {} }
    return "";
  }

  private async download(asset: ResolvedAsset, dest: string, sha: string): Promise<void> {
    const picked = selectDownloader((cmd) => DemoFiles.which(cmd)); if (picked.note) DemoLog.say(picked.note);
    for (let tries = 0; tries < 5; tries++) if (await this.tryDownload(await directUrl(asset.url, sha), dest, asset.name)) return;
    DemoLog.die("could not download " + asset.name);
  }

  private async tryDownload(url: string, dest: string, filename: string): Promise<boolean> {
    const picked = selectDownloader((cmd) => DemoFiles.which(cmd));
    if (picked.kind === "aria2c") return spawnSync(picked.bin as string, buildAria2Args(url, dirname(dest), filename), { stdio: "inherit" }).status === 0;
    if (picked.kind === "curl") return spawnSync(picked.bin as string, ["-fSL", "-C", "-", "-o", dest, url], { stdio: "inherit" }).status === 0;
    const response = await fetch(url, { headers: { "User-Agent": "losos-demo" } });
    if (!response.ok || !response.body) return false;
    await pipeline(Readable.fromWeb(response.body as never), createWriteStream(dest)); return true;
  }

  private drop(...paths: string[]): void { for (const path of paths) rmSync(path, { force: true }); }
}
