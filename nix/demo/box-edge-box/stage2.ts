#!/usr/bin/env bun
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { ImageStore } from "./stage2-images.ts";
import { DemoLog, ToolFinder, type Stage2Config } from "./stage2-machine.ts";
import { VmLab } from "./stage2-vm.ts";

class Stage2 {
  private readonly cfg: Stage2Config;
  constructor(configPath: string) { this.cfg = JSON.parse(readFileSync(configPath, "utf8")) as Stage2Config; }

  async run(cmd: string): Promise<void> {
    if (cmd === "download" || cmd === "build") { const tools = new ToolFinder(this.cfg).require(); await new ImageStore(this.cfg, tools).downloadAll(); return; }
    if (cmd === "demo" || cmd === "run") { const tools = new ToolFinder(this.cfg).require(); const images = new ImageStore(this.cfg, tools); await images.downloadAll(); new VmLab(this.cfg, tools, images).start(); return; }
    const lab = new VmLab(this.cfg, { qemu: "", img: "", swtpm: "", ovmf: { code: "", vars: "" } }, new ImageStore(this.cfg, { qemu: "", img: "", swtpm: "", ovmf: { code: "", vars: "" } }));
    if (cmd === "down") { lab.down(); return; }
    if (cmd === "host-mdns-off") { lab.hostMdnsOff(); return; }
    if (cmd === "clean") { lab.clean(); return; }
    if (cmd === "-h" || cmd === "--help") { console.log("usage: bun " + process.argv[1] + " [download|build|demo|run|down|host-mdns-off|clean]"); return; }
    DemoLog.die("usage: bun " + process.argv[1] + " [download|build|demo|run|down|host-mdns-off|clean]");
  }
}

if (import.meta.main) {
  const cmd = process.argv[2] || "run";
  const configPath = process.argv[3] || join(dirname(process.argv[1] ?? import.meta.path), "config.json");
  new Stage2(configPath).run(cmd).catch((error) => DemoLog.die(error instanceof Error ? error.message : String(error)));
}
