import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { buildEdgeArgs, buildLanNetdev, buildSlowArgs, buildSwtpmArgs, evaluateInstallPoll } from "./release.ts";
import { type Tools, ImageStore } from "./stage2-images.ts";
import { DemoFiles, DemoLog, type Stage2Config } from "./stage2-machine.ts";

export class VmLab {
  private readonly stateDir: string;
  constructor(private readonly cfg: Stage2Config, private readonly tools: Tools, private readonly images: ImageStore) { this.stateDir = join(cfg.dir, "state"); }

  start(): void { mkdirSync(this.stateDir, { recursive: true }); this.startDhcp(); this.startEdge(); this.startBox(1); this.startBox(2); this.hostMdnsUp(); DemoLog.say("demo started in " + this.cfg.dir + "; stop with: bun " + process.argv[1] + " down"); }
  down(): void { this.hostMdnsOff(); for (const name of ["box1", "box2", "edge", "dhcp"]) DemoFiles.stopPid(join(this.stateDir, name + ".pid")); for (const n of [1, 2]) DemoFiles.stopPid(join(this.stateDir, "tpm" + n, "swtpm.pid")); DemoLog.say("down (disks and images kept in " + this.cfg.dir + ")"); }
  clean(): void { this.down(); rmSync(this.cfg.dir, { recursive: true, force: true }); DemoLog.say("deleted " + this.cfg.dir); }
  hostMdnsOff(): void { DemoFiles.stopPid(join(this.stateDir, "plug2tap.pid")); const tap = "vde-tap77"; if (!existsSync("/sys/class/net/" + tap)) return; const ip = this.ipCmd(); if (ip && this.asRoot([ip, "link", "del", tap]) === 0) DemoLog.say("removed " + tap); }

  private startDhcp(): void { DemoFiles.stopPid(join(this.stateDir, "dhcp.pid")); const lan = spawn(process.execPath, [join(this.cfg.dir, "lan-dhcp.ts"), String(this.cfg.lanPort)], { detached: true, stdio: "ignore" }); lan.unref(); writeFileSync(join(this.stateDir, "dhcp.pid"), String(lan.pid)); }
  private startEdge(): void {
    const disk = this.overlay(this.images.path("edge-gateway"), join(this.stateDir, "edge.qcow2"));
    const nets = ["-netdev", "user,id=wan,hostfwd=tcp:127.0.0.1:18443-:8443,hostfwd=tcp:127.0.0.1:19443-:443", "-device", "virtio-net-pci,netdev=wan,mac=52:54:00:ed:9e:00", "-netdev", buildLanNetdev(this.cfg.lanPort), "-device", "virtio-net-pci,netdev=lan,mac=52:54:00:ed:9e:01"];
    this.launch([...this.baseArgs("losos-edge", 2048), ...this.ovmfArgs("edge"), "-drive", "file=" + disk + ",if=virtio,format=qcow2,discard=unmap", ...nets], "edge");
    DemoLog.say("edge gateway: manage page forwarded to http://127.0.0.1:18443/manage/");
  }

  private startBox(n: number): void {
    const name = "box" + n, disk = join(this.stateDir, name + (this.cfg.mode === "light" ? "-demo.qcow2" : ".qcow2"));
    if (this.cfg.mode === "light") {
      this.overlay(this.images.path("demo-disk"), disk);
      this.launch([...this.baseArgs(name, this.cfg.boxMem), ...this.ovmfArgs(name), "-drive", "file=" + disk + ",if=none,id=hd,format=qcow2,discard=unmap", "-device", "virtio-blk-pci,drive=hd,bootindex=0", ...this.boxNets(n)], name);
    } else {
      if (!existsSync(disk)) { const p = spawnSync(this.tools.img, ["create", "-q", "-f", "qcow2", disk, "40G"], { encoding: "utf8" }); if (p.status !== 0) DemoLog.die("qemu-img create failed for " + disk + ": " + (p.stderr || "").trim()); }
      if (!existsSync(join(this.stateDir, name + "-installed"))) {
        this.launch([...this.baseArgs(name, this.cfg.boxMem), ...this.ovmfArgs(name), "-drive", "file=" + disk + ",if=virtio,format=qcow2,discard=unmap", "-drive", "if=none,id=cd,format=raw,readonly=on,media=cdrom,file=" + this.images.path("installer-iso"), "-device", "ide-cd,drive=cd,bootindex=0", ...this.tpmArgs(n), ...this.boxNets(n)], name);
        this.waitInstall(n, name, disk); DemoFiles.stopPid(join(this.stateDir, name + ".pid")); rmSync(join(this.stateDir, name + ".qmp"), { force: true }); writeFileSync(join(this.stateDir, name + "-installed"), new Date().toISOString() + "\n");
      }
      this.launch([...this.baseArgs(name, this.cfg.boxMem), ...this.ovmfArgs(name), "-drive", "file=" + disk + ",if=none,id=hd,format=qcow2,discard=unmap", "-device", "virtio-blk-pci,drive=hd,bootindex=0", ...this.tpmArgs(n), ...this.boxNets(n)], name);
    }
    DemoLog.say("box " + n + ": https://127.0.0.1:" + (18081 + n - 1) + "/");
  }

  private boxNets(n: number): string[] { return ["-netdev", buildLanNetdev(this.cfg.lanPort), "-device", "virtio-net-pci,netdev=lan,mac=52:54:00:b0:1" + n + ":01", "-netdev", "user,id=host,hostfwd=tcp:127.0.0.1:" + (18080 + n) + "-:443", "-device", "virtio-net-pci,netdev=host,mac=52:54:00:b0:1" + n + ":02", ...buildEdgeArgs(this.cfg.officialEdge)]; }
  private tpmArgs(n: number): string[] { const sock = this.startSwtpm(n); return ["-chardev", "socket,id=chrtpm,path=" + sock, "-tpmdev", "emulator,id=tpm0,chardev=chrtpm", "-device", "tpm-tis,tpmdev=tpm0"]; }
  private baseArgs(name: string, mem: number): string[] { return ["-name", name, "-machine", this.cfg.kvm ? "q35,accel=kvm" : "q35,accel=tcg", "-cpu", this.cfg.kvm ? "host" : "max", "-smp", "2", "-m", String(mem), "-device", "virtio-rng-pci", ...buildSlowArgs(this.cfg.kvm)]; }
  private ovmfArgs(name: string): string[] { if (!this.tools.ovmf.vars) return ["-bios", this.tools.ovmf.code]; const vars = join(this.stateDir, name + "-efivars.fd"); if (!existsSync(vars)) writeFileSync(vars, readFileSync(this.tools.ovmf.vars)); return ["-drive", "if=pflash,format=raw,unit=0,readonly=on,file=" + this.tools.ovmf.code, "-drive", "if=pflash,format=raw,unit=1,file=" + vars]; }

  private launch(args: string[], name: string): void {
    const pidFile = join(this.stateDir, name + ".pid"); if (DemoFiles.alive(DemoFiles.readPid(pidFile))) { DemoLog.say(name + " already running"); return; }
    rmSync(pidFile, { force: true });
    const daemon = ["-display", "none", "-serial", "file:" + join(this.stateDir, name + ".log"), "-qmp", "unix:" + join(this.stateDir, name + ".qmp") + ",server,nowait", "-daemonize", "-pidfile", pidFile];
    if (spawnSync(this.tools.qemu, [...args, ...daemon], { stdio: "inherit" }).status !== 0) DemoLog.die("could not start " + name);
    if (!DemoFiles.alive(DemoFiles.readPid(pidFile))) { DemoLog.tail(join(this.stateDir, name + ".log"), 40); DemoLog.die(name + " exited right after starting; see " + join(this.stateDir, name + ".log")); }
  }

  private overlay(base: string, dest: string): string {
    if (existsSync(dest)) return dest;
    const p = spawnSync(this.tools.img, ["create", "-f", "qcow2", "-F", "qcow2", "-b", resolve(base), dest], { encoding: "utf8" });
    if (p.status !== 0) DemoLog.die("qemu-img create failed: " + (p.stderr || "").trim()); return dest;
  }

  private startSwtpm(n: number): string {
    const tpmDir = join(this.stateDir, "tpm" + n), sock = join(tpmDir, "swtpm-sock"), pidFile = join(tpmDir, "swtpm.pid"), logFile = join(tpmDir, "swtpm.log"); mkdirSync(tpmDir, { recursive: true });
    if (DemoFiles.alive(DemoFiles.readPid(pidFile)) && existsSync(sock)) return sock;
    DemoFiles.stopPid(pidFile); rmSync(sock, { force: true }); rmSync(pidFile, { force: true });
    if (spawnSync(this.tools.swtpm, buildSwtpmArgs(tpmDir, sock, pidFile, logFile), { stdio: "inherit" }).status !== 0) { DemoLog.tail(logFile, 40); DemoLog.die("could not start swtpm for box " + n); }
    for (let i = 0; i < 50; i++) { const pid = DemoFiles.readPid(pidFile); if (existsSync(sock) && DemoFiles.alive(pid)) return sock; if (pid > 0 && !DemoFiles.alive(pid)) break; DemoFiles.sleep(0.1); }
    DemoLog.tail(logFile, 40); DemoLog.die("swtpm for box " + n + " did not start");
  }

  private waitInstall(n: number, name: string, disk: string): void {
    const started = Date.now(), pidFile = join(this.stateDir, name + ".pid"), installerLog = join(this.stateDir, name + ".log"), tpmLog = join(this.stateDir, "tpm" + n, "swtpm.log");
    let lastSize = -1, quiet = 0, warned = false; DemoLog.say("box " + n + ": installer running unattended; watching " + disk);
    for (;;) { DemoFiles.sleep(10); let size = 0; try { size = statSync(disk).size; } catch { size = 0; } if (size === lastSize) quiet++; else quiet = 0; lastSize = size; const elapsedMs = Date.now() - started;
      const result = evaluateInstallPoll({ alive: DemoFiles.alive(DemoFiles.readPid(pidFile)), diskBytes: size, quietPolls: quiet, elapsedMs });
      DemoLog.say("box " + n + ": installing, disk " + Math.round(size / 1048576) + " MiB");
      if (result === "done") return;
      if (result === "failed_exited_empty") { DemoLog.tail(installerLog, 40); if (existsSync(tpmLog)) DemoLog.tail(tpmLog, 40); DemoLog.die("box " + n + ": installer exited before writing the disk (disk " + Math.round(size / 1048576) + " MiB); see " + installerLog); }
      if (result === "failed_timeout") DemoLog.die("box " + n + ": installation did not finish in 150 minutes");
      if (!warned && elapsedMs >= 300000 && size < 64 * 1024 * 1024) { warned = true; DemoLog.say("box " + n + ": disk is still " + Math.round(size / 1048576) + " MiB after 5 minutes; see " + installerLog); } }
  }

  private hostMdnsUp(): void { if (!this.cfg.hostMdns) return; DemoLog.say("--host-mdns tap bridging is not active with the built-in QEMU multicast socket LAN; use http://127.0.0.1:18081/, http://127.0.0.1:18082/ or http://127.0.0.1:18443/ instead. VM-to-VM mDNS works automatically."); }
  private asRoot(args: string[]): number { return this.cfg.suCmd === "none" ? spawnSync(args[0], args.slice(1), { stdio: "inherit" }).status ?? 1 : spawnSync(this.cfg.suCmd, args, { stdio: "inherit" }).status ?? 1; }
  private ipCmd(): string { const found = DemoFiles.which("ip"); if (found) return found; for (const line of this.pullIp().split("\n")) { const cand = join(line.trim(), "bin", "ip"); if (line.trim() && existsSync(cand)) return cand; } return ""; }
  private pullIp(): string { const nixBin = this.cfg.nix || DemoFiles.which("nix") || ""; if (!nixBin) return ""; const extra = this.cfg.nixArgs ? this.cfg.nixArgs.trim().split(/\s+/).filter(Boolean) : []; const p = spawnSync(nixBin, ["--extra-experimental-features", "nix-command flakes", ...extra, "build", "--no-link", "--print-out-paths", "nixpkgs#iproute2"], { encoding: "utf8" }); return p.status === 0 ? (p.stdout || "").trim() : ""; }
}
