#!/usr/bin/env bun
// nix/demo/edge-lan/run.ts — two losos boxes and an edge gateway on one virtual
// network, without the edge first, then with it.
//
// Port of run.sh, preserving its subcommands, ordering and cleanup: scenario A,
// no edge anywhere — both boxes search their network, find nothing, refuse
// sharing in their own words, and one reboots to show the state holds;
// scenario B, the edge is switched on — both boxes find it by mDNS
// within a scan, the Mesh pane says so and the sharing switches go live; the
// edge is switched off and both notice; it returns and the gate reopens. See
// nix/demo/edge-lan/CHECKLIST.md, handbook/docs/in-depth/mesh.md, "Finding
// the edge", and backend/src/edge.rs.
//
// Usage:
//   nix/demo/edge-lan/run.ts build [--iso PATH]   build the edge VM and the ISO
//   nix/demo/edge-lan/run.ts up                   start the LAN and the edge,
//                                             install each box from the ISO,
//                                             boot and claim them (prints the
//                                             admin keys)
//   nix/demo/edge-lan/run.ts walk                 the walkthrough, over the API:
//                                             scenario A (edge off) then B
//   nix/demo/edge-lan/run.ts join [N]             turn a box's mesh join on for
//                                             real (a rebuild on the box)
//   nix/demo/edge-lan/run.ts publish              name the boxes boxa, boxb, …,
//                                             turn their edge path on (a
//                                             rebuild each), and reach every
//                                             box by its public name through
//                                             the edge
//   nix/demo/edge-lan/run.ts edge off|on          power the edge off, or back on
//   nix/demo/edge-lan/run.ts api [N] METHOD PATH  one request to box N (default 1)
//   nix/demo/edge-lan/run.ts status               what is running
//   nix/demo/edge-lan/run.ts down                 stop everything (keeps disks)
//   nix/demo/edge-lan/run.ts clean                stop and delete the state dir
//
// Host requirements (everything else comes through `nix shell`):
//   * nix with flakes (https://nixos.org/download), 20 GB of free disk per
//     box, RAM to give each box (LOSOS_BOX_MEM, 8 GB default; 4 GB works for
//     the walkthrough);
//   * /dev/kvm for a demo that takes minutes rather than hours — without it
//     QEMU falls back to software emulation and each install takes about 45
//     minutes;
//   * bun on the PATH (this file replaced run.sh, which box-edge-box drove);
//   * no root: the VMs talk over a VDE switch (a unix socket), and the host
//     reaches them through QEMU port forwards on 127.0.0.1.
//
// Knobs (environment variables):
//   LOSOS_BOXES           2        how many boxes (1 shows the gate on one box)
//   LOSOS_BOX_PORT        8080     box 1's web UI on the host; box N is +N-1
//                                  (http://127.0.0.1:8080/…)
//   LOSOS_EDGE_API_PORT   8443     the edge's registrar …/health
//   LOSOS_EDGE_HTTPS_PORT 9443     the edge's Traefik, where published boxes
//                                  answer
//   LOSOS_BOX_MEM/CPUS/DISK_GB, LOSOS_BOX_PASSWORD, LOSOS_FLAKE,
//   LOSOS_NIX_ARGS, LOSOS_BOX_VNC (7 by default; box N's VNC is +N-1)
//
// State lives in $LOSOS_DEMO_STATE (default nix/demo/edge-lan/state,
// gitignored): the VDE socket, the disks, QMP sockets, logs, and the admin
// keys.

import { spawnSync, spawn } from "node:child_process";
import { createHash } from "node:crypto";
import {
  accessSync,
  chmodSync,
  closeSync,
  constants as fsConstants,
  existsSync,
  mkdirSync,
  openSync,
  readFileSync,
  readdirSync,
  realpathSync,
  rmSync,
  statSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { connect } from "node:net";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const env = process.env as Record<string, string | undefined>;
const arg0 = process.argv[1] || "nix/demo/edge-lan/run.ts";
const here = dirname(fileURLToPath(import.meta.url));
const repo = resolve(here, "..", "..", "..");

function envNum(name: string, fallback: number): number {
  const raw = env[name];
  if (raw === undefined || raw === "") return fallback;
  const parsed = Number.parseInt(raw, 10);
  return Number.isFinite(parsed) ? parsed : fallback;
}

const state = env.LOSOS_DEMO_STATE || join(here, "state");
const boxes = envNum("LOSOS_BOXES", 2);
const boxPort = envNum("LOSOS_BOX_PORT", 8080);
const edgeApiPort = envNum("LOSOS_EDGE_API_PORT", 8443);
const edgeHttpsPort = envNum("LOSOS_EDGE_HTTPS_PORT", 9443);
const boxMem = env.LOSOS_BOX_MEM || "8192";
const boxCpus = env.LOSOS_BOX_CPUS || "4";
const boxDiskGb = env.LOSOS_BOX_DISK_GB || "40";
const boxVnc = envNum("LOSOS_BOX_VNC", 7);
// The password the claim sets on the boxes. Demo only; change it after.
const boxPassword = env.LOSOS_BOX_PASSWORD || "Losos-demo-2026!";
const flake = env.LOSOS_FLAKE || repo;
const localRef = flake.startsWith("/") || flake.startsWith(".") || flake.startsWith("path:");
if (!localRef && !/^github:dasmatus\/losos\/v\d+\.\d+\.\d+$/.test(flake)) die(`LOSOS_FLAKE "${flake}" must name a tagged release (github:dasmatus/losos/vX.Y.Z) or a local path`);
// Extra `nix` arguments, e.g. input overrides on a machine that cannot reach
// GitHub. Word-split on purpose.
const nixArgs = env.LOSOS_NIX_ARGS ? env.LOSOS_NIX_ARGS.trim().split(/\s+/).filter(Boolean) : [];

function log(...parts: string[]): void {
  const stamp = new Date().toTimeString().slice(0, 8);
  process.stderr.write(`\x1b[1;36m[${stamp}]\x1b[0m ${parts.join(" ")}\n`);
}
function die(message: string): never {
  process.stderr.write(`\x1b[1;31merror:\x1b[0m ${message}\n`);
  process.exit(1);
}
function sleep(ms: number): Promise<void> {
  return new Promise((resolveSleep) => setTimeout(resolveSleep, ms));
}

// ── Tools through nix shell ────────────────────────────────────────────────
// One `nix shell` per tool set rather than requiring installs. The closure
// is fetched once from cache.nixos.org and then cached locally. Only the
// tools with no native equivalent left are fetched this way: talking QMP and
// to the boxes' HTTP APIs is done natively below, where the shell version
// spawned a fresh nix shell (python3, jq, curl) on every poll.
const tools = ["nixpkgs#qemu", "nixpkgs#vde2", "nixpkgs#swtpm", "nixpkgs#curl"];
function nixShellArgs(cmd: string, args: string[]): string[] {
  return [...nixArgs, "shell", "--inputs-from", flake, ...tools, "-c", cmd, ...args];
}
function inTools(cmd: string, ...args: string[]): void {
  const p = spawnSync("nix", nixShellArgs(cmd, args), { stdio: "inherit" });
  if (p.error) die(`nix shell ${cmd}: ${p.error.message}`);
  if (p.status !== 0) die(`nix shell ${cmd} failed (${p.status ?? "signal"})`);
}
function inToolsOutput(cmd: string, ...args: string[]): string {
  const p = spawnSync("nix", nixShellArgs(cmd, args), { encoding: "utf8", stdio: ["ignore", "pipe", "inherit"] });
  if (p.error || p.status !== 0) return "";
  return (p.stdout ?? "").trim();
}
function nixBuild(...args: string[]): void {
  const p = spawnSync("nix", [...nixArgs, "build", ...args], { stdio: "inherit" });
  if (p.error) die(`nix build: ${p.error.message}`);
  if (p.status !== 0) die(`nix build ${args.join(" ")} failed (${p.status ?? "signal"})`);
}

function haveKvm(): boolean {
  try {
    accessSync("/dev/kvm", fsConstants.W_OK);
    return true;
  } catch {
    return false;
  }
}
const accelArgs = haveKvm() ? ["-enable-kvm", "-cpu", "host"] : ["-cpu", "max"];

function isSocket(path: string): boolean {
  try {
    return statSync(path).isSocket();
  } catch {
    return false;
  }
}
function fileNonEmpty(path: string): boolean {
  try {
    return statSync(path).size > 0;
  } catch {
    return false;
  }
}
function pidAlive(pid: number): boolean {
  if (!Number.isInteger(pid) || pid <= 0) return false;
  return spawnSync("kill", ["-0", String(pid)], { stdio: "ignore" }).status === 0;
}
function readPid(path: string): number {
  try {
    return Number(readFileSync(path, "utf8").trim());
  } catch {
    return NaN;
  }
}

// ── QMP ────────────────────────────────────────────────────────────────────
// QMP over the VM's unix socket: greeting, qmp_capabilities, then the one
// command. Events arriving in between are skipped.
function qmpOnce(sock: string, execute: string, args?: unknown): Promise<unknown> {
  return new Promise((resolveQmp, rejectQmp) => {
    const socket = connect(sock);
    let buffer = "";
    let phase = 0; // 0: greeting, 1: capabilities sent, 2: command sent
    let settled = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const finish = (value?: unknown, error?: Error) => {
      if (settled) return;
      settled = true;
      if (timer !== undefined) clearTimeout(timer);
      socket.destroy();
      if (error) rejectQmp(error);
      else resolveQmp(value);
    };
    timer = setTimeout(() => finish(undefined, new Error(`QMP ${execute} timed out`)), 15000);
    socket.on("data", (chunk) => {
      buffer += chunk.toString();
      let newline = buffer.indexOf("\n");
      while (newline >= 0) {
        const line = buffer.slice(0, newline);
        buffer = buffer.slice(newline + 1);
        newline = buffer.indexOf("\n");
        if (!line.trim()) continue;
        let msg: Record<string, unknown>;
        try {
          msg = JSON.parse(line) as Record<string, unknown>;
        } catch {
          continue;
        }
        if (phase === 0) {
          phase = 1;
          socket.write(JSON.stringify({ execute: "qmp_capabilities" }) + "\n");
        } else if (phase === 1) {
          if ("return" in msg || "error" in msg) {
            phase = 2;
            const cmd: Record<string, unknown> = { execute };
            if (args !== undefined) cmd.arguments = args;
            socket.write(JSON.stringify(cmd) + "\n");
          }
        } else if ("return" in msg) {
          finish(msg.return);
          return;
        } else if ("error" in msg) {
          finish(undefined, new Error(JSON.stringify(msg.error)));
          return;
        }
      }
    });
    socket.on("error", (err) => finish(undefined, err));
    socket.on("close", () => finish(undefined, new Error("QMP socket closed")));
  });
}
async function alive(sock: string): Promise<boolean> {
  if (!isSocket(sock)) return false;
  try {
    const status = (await qmpOnce(sock, "query-status")) as { status?: string } | undefined;
    return status?.status === "running";
  } catch {
    return false;
  }
}
async function qmpQuiet(sock: string, execute: string, args?: unknown): Promise<void> {
  try {
    await qmpOnce(sock, execute, args);
  } catch {
    // The VM is going away anyway; the callers sleep and look again.
  }
}

// ── Boxes: ports, keys, API ────────────────────────────────────────────────
// Everything about box N is keyed on N: disk, TPM state, QMP socket, MACs,
// the host port (box_port + N - 1) and the admin key. The two boxes are
// identical installs from the same ISO, which is the point: nothing on a box
// is demo-specific or knows about the other.
function portOf(n: number): number {
  return boxPort + n - 1;
}
function keyOf(n: number): string {
  return join(state, `admin-key-${n}`);
}
type ApiResult = { status: number; text: string; json: any; error?: string };

async function boxApi(
  n: number,
  method: string,
  path: string,
  body?: string,
  contentType = "application/json",
): Promise<ApiResult> {
  let token = "";
  if (fileNonEmpty(keyOf(n))) token = readFileSync(keyOf(n), "utf8").trim();
  const headers: Record<string, string> = {};
  if (token) headers.Authorization = `Bearer ${token}`;
  if (body !== undefined) headers["Content-Type"] = contentType;
  try {
    const res = await fetch(`http://127.0.0.1:${portOf(n)}${path}`, {
      method,
      headers,
      ...(body !== undefined ? { body } : {}),
      signal: AbortSignal.timeout(15000),
    });
    const text = await res.text();
    let json: any = null;
    try {
      json = JSON.parse(text);
    } catch {
      json = null;
    }
    return { status: res.status, text, json };
  } catch (e) {
    return { status: 0, text: "", json: null, error: e instanceof Error ? e.message : String(e) };
  }
}

async function edgeDoc(n: number): Promise<ApiResult> {
  return boxApi(n, "GET", "/api/edge");
}

function compactEdge(doc: any): string {
  return JSON.stringify({
    reachable: doc?.reachable,
    official: doc?.official,
    edges: (Array.isArray(doc?.edges) ? doc.edges : []).map((e: any) => ({
      url: e?.url,
      source: e?.source,
      official: e?.official,
    })),
  });
}

// ── build ──────────────────────────────────────────────────────────────────
function cmdBuild(args: string[]): void {
  let iso = "";
  for (let i = 0; i < args.length; i++) {
    if (args[i] === "--iso") {
      if (i + 1 >= args.length) die("build: --iso needs a path");
      iso = args[++i];
    } else {
      die(`build: unknown argument ${args[i]}`);
    }
  }
  log("building the edge VM (nixosConfigurations.edge-demo)");
  nixBuild("-o", join(state, "edge-vm"), `${flake}#nixosConfigurations.edge-demo.config.system.build.vm`);
  const isoLink = join(state, "losos.iso");
  if (iso) {
    let readable = false;
    try {
      accessSync(iso, fsConstants.R_OK);
      readable = true;
    } catch {
      readable = false;
    }
    if (!readable) die(`no ISO at ${iso}`);
    rmSync(isoLink, { force: true });
    symlinkSync(realpathSync(iso), isoLink);
    log(`using the ISO at ${iso}`);
  } else {
    log("building the installer ISO (this compiles the control plane; minutes to tens of minutes)");
    nixBuild("-o", join(state, "iso"), `${flake}#nixosConfigurations.iso.config.system.build.isoImage`);
    const isoDir = join(state, "iso", "iso");
    const found = readdirSync(isoDir)
      .filter((name) => name.endsWith(".iso"))
      .sort()[0];
    if (!found) die(`no ISO built under ${isoDir}`);
    rmSync(isoLink, { force: true });
    symlinkSync(join(isoDir, found), isoLink);
  }
  log(`built: ${join(state, "edge-vm", "bin", "run-edge-vm")} and ${isoLink}`);
}

// ── the LAN ────────────────────────────────────────────────────────────────
function lanUp(): void {
  if (isSocket(join(state, "lan.sock", "ctl")) && pidAlive(readPid(join(state, "vde.pid")))) {
    return;
  }
  rmSync(join(state, "lan.sock"), { recursive: true, force: true });
  rmSync(join(state, "vde.pid"), { force: true });
  log("starting the virtual LAN (vde_switch)");
  inTools("vde_switch", "-s", join(state, "lan.sock"), "-d", "-p", join(state, "vde.pid"), "-M", join(state, "vde.mgmt"));
}

// ── the edge ───────────────────────────────────────────────────────────────
async function edgeUp(): Promise<void> {
  const qmpSock = join(state, "edge.qmp");
  if (await alive(qmpSock)) {
    log("edge already running");
    return;
  }
  const edgeVm = join(state, "edge-vm", "bin", "run-edge-vm");
  let executable = false;
  try {
    accessSync(edgeVm, fsConstants.X_OK);
    executable = true;
  } catch {
    executable = false;
  }
  if (!executable) die(`no edge VM; run: ${arg0} build`);
  lanUp();
  log(`starting the edge VM (serial console in ${join(state, "edge.log")})`);
  rmSync(qmpSock, { force: true });
  // The run script honours NIX_DISK_IMAGE for the root disk and QEMU_OPTS for
  // extras; the LAN socket and the API port reach it by the two variables
  // nix/demo/edge-lan/edge-vm.nix names. It wants to be the terminal's child, so
  // it gets a pty-less stdin and a log for a stdout.
  const toolsPath = inToolsOutput("sh", "-c", "echo $PATH");
  const logFd = openSync(join(state, "edge.log"), "w");
  const child = spawn(edgeVm, [], {
    cwd: state,
    env: {
      ...process.env,
      NIX_DISK_IMAGE: join(state, "edge.qcow2"),
      LOSOS_LAN_SOCK: join(state, "lan.sock"),
      LOSOS_EDGE_API_PORT: String(edgeApiPort),
      LOSOS_EDGE_HTTPS_PORT: String(edgeHttpsPort),
      // No -accel here: the run script already asks for accel=kvm:tcg, and
      // QEMU refuses the two spellings together.
      QEMU_OPTS: `-qmp unix:${qmpSock},server,nowait`,
      PATH: toolsPath || env.PATH || "",
    },
    stdio: ["ignore", logFd, logFd],
    detached: true,
  });
  closeSync(logFd);
  if (child.pid !== undefined) writeFileSync(join(state, "edge.pid"), `${child.pid}\n`);
  child.unref();
  log(`waiting for the edge's registrar (http://127.0.0.1:${edgeApiPort}/health)`);
  for (let i = 0; i < 180; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${edgeApiPort}/health`, {
        signal: AbortSignal.timeout(2000),
      });
      if (res.ok) {
        log("edge is up and advertising _losos-edge._tcp on the LAN");
        return;
      }
    } catch {
      // Not answering yet.
    }
    await sleep(2000);
  }
  die(`the edge did not answer in 6 minutes; see ${join(state, "edge.log")}`);
}

async function edgeOff(): Promise<void> {
  const qmpSock = join(state, "edge.qmp");
  if (!(await alive(qmpSock))) {
    log("edge is not running");
    return;
  }
  log("powering the edge off");
  await qmpQuiet(qmpSock, "quit");
  await sleep(1000);
}

// ── the boxes ──────────────────────────────────────────────────────────────
function boxQemu(n: number, boot: string): void {
  // boot: "d" (install medium first) or "c" (disk first)
  rmSync(join(state, `box${n}.qmp`), { force: true });
  const tpmDir = join(state, `tpm${n}`);
  mkdirSync(tpmDir, { recursive: true });
  // swtpm: the installer enrols the disk key into it, so the installed box
  // unlocks with no passphrase. Same state dir for the install and every boot.
  const tpmSock = join(tpmDir, "swtpm-sock");
  if (!isSocket(tpmSock) || !pidAlive(readPid(join(tpmDir, "swtpm.pid")))) {
    inTools(
      "swtpm", "socket", "--tpm2", "--tpmstate", `dir=${tpmDir}`,
      "--ctrl", `type=unixio,path=${tpmSock}`, "--pid", `file=${join(tpmDir, "swtpm.pid")}`,
      "--log", `file=${join(tpmDir, "swtpm.log")}`, "-d",
    );
  }
  // Two NICs: the LAN (DHCP from the edge, mDNS to find it) and a restricted
  // user network that carries ONLY the host's port forward to the web UI —
  // restrict=on means the box cannot reach anything through it, so its one
  // road to the internet is the edge's NAT, and the edge going away really
  // does leave it with no edge anywhere.
  inTools(
    "qemu-system-x86_64",
    "-name", `losos-box${n}`, "-machine", "q35", ...accelArgs, "-smp", boxCpus, "-m", boxMem,
    "-drive", `file=${join(state, `box${n}.qcow2`)},if=virtio,format=qcow2,discard=unmap`,
    "-cdrom", join(state, "losos.iso"), "-boot", `order=${boot}`,
    "-netdev", `vde,id=lan,sock=${join(state, "lan.sock")}`,
    "-device", `virtio-net-pci,netdev=lan,mac=52:54:00:b0:1${n}:01`,
    "-netdev", `user,id=host,restrict=on,hostfwd=tcp:127.0.0.1:${portOf(n)}-:80`,
    "-device", `virtio-net-pci,netdev=host,mac=52:54:00:b0:1${n}:02`,
    "-chardev", `socket,id=chrtpm,path=${tpmSock}`,
    "-tpmdev", "emulator,id=tpm0,chardev=chrtpm", "-device", "tpm-tis,tpmdev=tpm0",
    "-device", "virtio-rng-pci",
    "-display", "none", "-vnc", `127.0.0.1:${boxVnc + n - 1}`,
    "-qmp", `unix:${join(state, `box${n}.qmp`)},server,nowait`,
    "-serial", `file:${join(state, `box${n}-serial.log`)}`,
    "-daemonize", "-pidfile", join(state, `box${n}.pid`),
  );
}

async function screenDigest(n: number): Promise<string> {
  // A digest of the console, for the "is it done" heuristic below.
  const ppm = join(state, `screen${n}.ppm`);
  await qmpQuiet(join(state, `box${n}.qmp`), "screendump", { filename: ppm });
  if (!fileNonEmpty(ppm)) return "none";
  return createHash("sha256").update(readFileSync(ppm)).digest("hex").slice(0, 16);
}

async function boxInstall(n: number): Promise<void> {
  if (!existsSync(join(state, "losos.iso"))) die(`no ISO; run: ${arg0} build`);
  const installedMarker = join(state, `installed${n}`);
  if (fileNonEmpty(installedMarker)) {
    log(`box ${n} already installed (${join(state, `box${n}.qcow2`)})`);
    return;
  }
  if (await alive(join(state, `box${n}.qmp`))) die(`box ${n}'s VM is already running`);
  lanUp();
  const disk = join(state, `box${n}.qcow2`);
  rmSync(disk, { force: true });
  inTools("qemu-img", "create", "-q", "-f", "qcow2", disk, `${boxDiskGb}G`);
  log(
    `box ${n}: booting the installer ISO; it installs itself unattended ` +
      `(${haveKvm() ? "a few minutes" : "about 45 minutes without KVM"})`,
  );
  log(`watch it on VNC 127.0.0.1:${5900 + boxVnc + n - 1} if you like`);
  boxQemu(n, "d");
  // The installer ends on a shell that says "done. Remove the install medium
  // and reboot"; there is no serial copy of that line, so completion is read
  // off the machine: the console stops changing and the disk stops growing.
  const started = Date.now();
  let last = "";
  let lastSize = "";
  let same = 0;
  let minutes = 0;
  for (;;) {
    await sleep(30000);
    if (!(await alive(join(state, `box${n}.qmp`)))) {
      die(`box ${n}'s VM exited during the install; see ${join(state, `box${n}-serial.log`)}`);
    }
    const digest = await screenDigest(n);
    let size = 0;
    try {
      size = statSync(disk).size;
    } catch {
      size = 0;
    }
    if (digest === last && String(size) === lastSize) same += 1;
    else same = 0;
    last = digest;
    lastSize = String(size);
    minutes = Math.floor((Date.now() - started) / 60000);
    process.stderr.write(
      `\r  box ${n} installing… ${minutes} min, disk ${Math.floor(size / 1048576)} MiB   `,
    );
    // Six quiet samples (three minutes) after the first ten minutes.
    if (same >= 6 && minutes >= 10) break;
    if (minutes >= 150) die(`box ${n}'s install did not finish in 150 minutes`);
  }
  process.stderr.write("\n");
  log(`box ${n}: install finished after ${minutes} min; shutting the installer down`);
  await qmpQuiet(join(state, `box${n}.qmp`), "quit");
  await sleep(2000);
  writeFileSync(installedMarker, `${new Date().toISOString().slice(0, 19)}Z\n`);
}

async function boxBoot(n: number): Promise<void> {
  if (!fileNonEmpty(join(state, `installed${n}`))) await boxInstall(n);
  if (await alive(join(state, `box${n}.qmp`))) {
    log(`box ${n} already running`);
    return;
  }
  lanUp();
  log(`box ${n}: booting from its disk`);
  boxQemu(n, "c");
}

async function waitBox(n: number): Promise<void> {
  // Until the web UI answers.
  log(`box ${n}: waiting for the web UI (http://127.0.0.1:${portOf(n)}/)`);
  for (let i = 0; i < 300; i++) {
    const r = await boxApi(n, "GET", "/api/health");
    if (r.status === 200) {
      log(`box ${n} is up`);
      return;
    }
    await sleep(2000);
  }
  die(`box ${n} did not answer in 10 minutes; see ${join(state, `box${n}-serial.log`)}`);
}

async function boxClaim(n: number): Promise<void> {
  if (fileNonEmpty(keyOf(n))) {
    log(`box ${n} already claimed; admin key in ${keyOf(n)}`);
    return;
  }
  log(
    `box ${n}: waiting for LosOS Cloud to finish its first start so the box can be claimed ` +
      `(minutes; ~45 without KVM)`,
  );
  for (;;) {
    const r = await boxApi(n, "GET", "/api/setup/claim");
    if (r.status === 200 && /"ready": *true/.test(r.text)) break;
    if (/"claimed": *true/.test(r.text)) {
      die(`box ${n} is already claimed and this run has no admin key; run: ${arg0} clean`);
    }
    await sleep(10000);
  }
  // The claim is the first-run password. From here it is a plain request:
  // the box names an IP literal in Host (the forward's), which the claim
  // route accepts as "this box".
  const r = await boxApi(n, "POST", "/api/setup/claim", JSON.stringify({ password: boxPassword }));
  if (r.status !== 200) die(`box ${n}: claim answered ${r.status}: ${r.text}`);
  const token = r.json?.token;
  if (typeof token !== "string" || !token) die(`box ${n}: claim answered 200 with no token: ${r.text}`);
  writeFileSync(keyOf(n), `${token}\n`, { mode: 0o600 });
  chmodSync(keyOf(n), 0o600);
  log(`box ${n} claimed. Password: ${boxPassword}   Admin key (spare): ${token}`);
}

async function eachBox(fn: (n: number) => Promise<void>): Promise<void> {
  for (let n = 1; n <= boxes; n++) await fn(n);
}

async function cmdUp(): Promise<void> {
  // The edge is the LAN's DHCP server and its road to the internet, and the
  // installer needs both; so it is up for the install and the first boot.
  // `walk` switches it off before scenario A.
  await edgeUp();
  // Sequential: two software-emulated installs at once would halve each
  // other's speed, and the heuristic that reads completion off the console
  // is per box anyway.
  await eachBox(boxInstall);
  await eachBox(boxBoot);
  await eachBox(waitBox);
  await eachBox(boxClaim);
  log(
    `ready. Open http://127.0.0.1:${boxPort}/mesh (box 1) and ` +
      `http://127.0.0.1:${boxPort + boxes - 1}/mesh (box ${boxes}), sign in with the password; then: ${arg0} walk`,
  );
}

// ── the walkthrough ────────────────────────────────────────────────────────
async function waitEdgeBox(n: number, want: boolean): Promise<void> {
  let doc: any = null;
  let found = false;
  for (let i = 0; i < 30; i++) {
    const r = await edgeDoc(n);
    doc = r.json;
    if (doc && doc.reachable === want) {
      found = true;
      break;
    }
    await sleep(5000);
    doc = null;
  }
  if (!found || !doc) {
    const fresh = await edgeDoc(n);
    die(`box ${n} still says reachable != ${want} after 150 s: ${fresh.text}`);
  }
  process.stderr.write(`   box ${n}: ${compactEdge(doc)}\n`);
}

async function waitEdge(want: boolean): Promise<void> {
  for (let n = 1; n <= boxes; n++) await waitEdgeBox(n, want);
}

async function refuseMesh(n: number): Promise<void> {
  // The gate closed: 409 in the daemon's words.
  const r = await boxApi(n, "POST", "/api/change", JSON.stringify({ mode: "mesh" }));
  if (r.status !== 409) {
    die(`box ${n}: expected a 409 with no edge, got ${r.status}: ${r.text}`);
  }
  const message = typeof r.json?.error === "string" ? r.json.error : r.text;
  process.stderr.write(`   box ${n}: 409 — ${message}\n`);
}

function requireClaimed(): void {
  for (let n = 1; n <= boxes; n++) {
    if (!fileNonEmpty(keyOf(n))) die(`box ${n} is not claimed; run: ${arg0} up`);
  }
}

async function cmdWalk(): Promise<void> {
  requireClaimed();
  await eachBox(waitBox);

  log("Scenario A — no edge proxy anywhere.");
  await edgeOff();
  log("A1. What each box found when it last looked (GET /api/edge); it looks every 20 s:");
  await waitEdge(false);
  log("    -> No edge proxy found, on every box. The Mesh pane says so and its sharing switches are greyed.");

  log("A2. Asking each box to share its storage anyway (POST /api/change mesh):");
  await eachBox(refuseMesh);
  log('    -> refused, nothing written. The switches say "Needs an edge proxy in reach."');

  log("A3. Everything that is not sharing still works: settings read back on every box.");
  for (let n = 1; n <= boxes; n++) {
    const r = await boxApi(n, "GET", "/api/settings");
    const picked = r.json
      ? JSON.stringify({
          hostName: r.json.hostName,
          clusterEnable: r.json.clusterEnable,
          sharingMyStorage: r.json.sharingMyStorage,
        })
      : r.text.trim();
    process.stderr.write(`   box ${n}: ${picked}\n`);
  }

  if (boxes >= 2) {
    log("A4. Rebooting box 2; it must come back saying the same.");
    await qmpQuiet(join(state, "box2.qmp"), "system_reset");
    await sleep(20000);
    await waitBox(2);
    await waitEdgeBox(2, false);
    await refuseMesh(2);
    log("    -> same state after the restart: local services up, no edge, sharing refused.");
  }

  log("Scenario B — the edge is switched on.");
  await edgeUp();
  log("B1. Both boxes find it by themselves (mDNS, _losos-edge._tcp), within one scan:");
  await waitEdge(true);
  log(
    "    -> Edge proxy found, On this network. The Mesh pane shows one row per edge with its sign " +
      "(check: official; warning: not signed by the LosOS root key — this demo edge carries no identity).",
  );
  log(
    `B2. The gate is open: the Join switch is live on every box. '${arg0} join N' performs the real ` +
      `join (a rebuild on the box); the pooled-storage steps B3/B4 need the mesh wiring listed in CHECKLIST.md.`,
  );

  log("B5. Powering the edge off; both boxes notice within two scans and refuse again:");
  await edgeOff();
  await waitEdge(false);
  await eachBox(refuseMesh);
  log("    -> and each box's own apps keep working; this is scenario A again.");

  log("B6. Bringing the edge back; the gate reopens with no hand on the boxes:");
  await edgeUp();
  await waitEdge(true);
  log(
    "done. The order above is nix/demo/edge-lan/CHECKLIST.md; the recording of the same walk " +
      "from the boxes' admin UI is made by nix/demo/edge-lan/record.ts.",
  );
}

async function cmdJoin(args: string[]): Promise<void> {
  const n = args[0] !== undefined ? Number.parseInt(args[0], 10) : 1;
  if (!Number.isInteger(n) || n < 1) die(`join: bad box number ${args[0]}`);
  if (!fileNonEmpty(keyOf(n))) die(`box ${n} is not claimed; run: ${arg0} up`);
  const r = await boxApi(n, "POST", "/api/change", JSON.stringify({ mode: "mesh" }));
  console.log(r.json ? JSON.stringify(r.json, null, 2) : r.text);
  if (r.status !== 200) die(`box ${n} refused (${r.status}); is the edge up?`);
  log(`accepted: box ${n} is rebuilding into mesh mode. Follow it with: ${arg0} api ${n} GET /api/status`);
}

// ── publishing the boxes through the edge ──────────────────────────────────
// The installed boxes are identical, name included, and the edge keys a box
// by its name; so each gets its own (boxa, boxb, …) together with the edge
// path (losos.edgeGateway.tunnel.enable), in one Apply. The edge enrols each box the first
// time it calls (lan.openEnrolment in edge-vm.nix) and Traefik routes
// <name>.losos.cfd down its tunnel. This host stands in for any computer that
// asks for a box by that name: the name is pointed at the edge, as a site's
// DNS would point it.
function nameOf(n: number): string {
  return `box${String.fromCharCode(96 + n)}`;
}

// through NAME PATH: status line and body of a request via the edge. This one
// stays curl: it needs --resolve (a name pointed at the edge, with the edge's
// own certificate for it), which fetch cannot express.
function through(name: string, path: string): { status: number; text: string } {
  const p = spawnSync(
    "nix",
    nixShellArgs("curl", [
      "--noproxy", "*",
      "-sk",
      "--max-time", "15",
      "-w", "\n%{http_code}",
      "--resolve", `${name}.losos.cfd:${edgeHttpsPort}:127.0.0.1`,
      `https://${name}.losos.cfd:${edgeHttpsPort}${path}`,
    ]),
    { encoding: "utf8" },
  );
  const out = p.stdout ?? "";
  const cut = out.lastIndexOf("\n");
  if (cut < 0) return { status: 0, text: out };
  const code = Number.parseInt(out.slice(cut + 1).trim(), 10);
  return { status: Number.isFinite(code) ? code : 0, text: out.slice(0, cut) };
}

async function cmdPublish(): Promise<void> {
  requireClaimed();
  if (!(await alive(join(state, "edge.qmp")))) await edgeUp();
  await waitEdge(true);
  for (let n = 1; n <= boxes; n++) {
    const name = nameOf(n);
    log(`box ${n}: naming it ${name} and turning its edge path on (Apply, a rebuild on the box)`);
    const body = `{ ... }:\n{\n  losos.hostName = "${name}";\n  losos.edgeGateway.tunnel.enable = true;\n}\n`;
    const r = await boxApi(n, "POST", "/api/apply", body, "text/plain");
    if (r.status !== 200) die(`box ${n}: Apply answered ${r.status}: ${r.text}`);
  }
  for (let n = 1; n <= boxes; n++) {
    const name = nameOf(n);
    log(`waiting for ${name}.losos.cfd to answer through the edge (the rebuild, then the first heartbeat)`);
    const started = Date.now();
    let r = through(name, "/nextcloud/status.php");
    while (r.status !== 200) {
      if (Math.floor((Date.now() - started) / 1000) >= 2400) {
        die(`${name} did not answer through the edge in 40 minutes: ${r.text}`);
      }
      await sleep(15000);
      r = through(name, "/nextcloud/status.php");
    }
    process.stderr.write(
      `   ${name}.losos.cfd/nextcloud/status.php through the edge: ${r.text.replace(/\n/g, "")}\n`,
    );
    const root = through(name, "/");
    process.stderr.write(
      `   ${name}.losos.cfd/ (the admin pages) through the edge: ${root.status}, they stay on the LAN\n`,
    );
  }
  log("every box answers by its public name through the edge. Switching the edge off:");
  await edgeOff();
  await waitEdge(false);
  for (let n = 1; n <= boxes; n++) {
    const name = nameOf(n);
    const pub = through(name, "/");
    const health = await boxApi(n, "GET", "/api/health");
    process.stderr.write(
      `   ${name}: public name ${pub.status || "gone"}, own page on the LAN ${health.status}\n`,
    );
  }
  log("and back on; the boxes find it and publish themselves again with no hand on them");
  await edgeUp();
  await waitEdge(true);
}

async function cmdApi(args: string[]): Promise<void> {
  let n = 1;
  const rest = [...args];
  if (rest[0] !== undefined && /^[0-9]/.test(rest[0])) {
    n = Number.parseInt(rest.shift() as string, 10);
  }
  if (rest.length < 2) die(`usage: ${arg0} api [N] METHOD PATH [BODY [CONTENT-TYPE]]`);
  const [method, path, body, contentType] = rest;
  const r = await boxApi(n, method, path, body, contentType || "application/json");
  process.stdout.write(`${r.text}\n${r.status}\n`);
  if (r.error) die(`box ${n} ${method} ${path}: ${r.error}`);
}

async function cmdEdge(args: string[]): Promise<void> {
  if (args[0] === "off") await edgeOff();
  else if (args[0] === "on") await edgeUp();
  else die(`usage: ${arg0} edge off|on`);
}

async function cmdStatus(): Promise<void> {
  console.log(`LAN switch: ${isSocket(join(state, "lan.sock", "ctl")) ? "up" : "down"}`);
  console.log(`edge VM:    ${(await alive(join(state, "edge.qmp"))) ? "running" : "stopped"}`);
  for (let n = 1; n <= boxes; n++) {
    const running = await alive(join(state, `box${n}.qmp`));
    const claimed = fileNonEmpty(keyOf(n));
    let line =
      `box ${n} VM:   ${running ? "running" : "stopped"} ` +
      `(${fileNonEmpty(join(state, `installed${n}`)) ? "installed" : "not installed"})`;
    if (claimed) line += `; claimed; web UI http://127.0.0.1:${portOf(n)}/`;
    console.log(line);
    if (running && claimed) {
      const r = await edgeDoc(n);
      const urls = Array.isArray(r.json?.edges) ? r.json.edges.map((e: any) => e?.url) : [];
      console.log(
        `  edge seen: ${JSON.stringify({ reachable: r.json?.reachable, official: r.json?.official, edges: urls })}`,
      );
    }
  }
}

async function cmdDown(): Promise<void> {
  log("stopping the VMs");
  for (let n = 1; n <= boxes; n++) {
    if (await alive(join(state, `box${n}.qmp`))) {
      await qmpQuiet(join(state, `box${n}.qmp`), "quit");
    }
    const tpmPid = join(state, `tpm${n}`, "swtpm.pid");
    if (existsSync(tpmPid)) {
      const pid = readPid(tpmPid);
      if (Number.isInteger(pid) && pid > 0) {
        spawnSync("kill", [String(pid)], { stdio: "ignore" });
      }
    }
  }
  await edgeOff();
  const vdePid = join(state, "vde.pid");
  if (existsSync(vdePid)) {
    const pid = readPid(vdePid);
    if (Number.isInteger(pid) && pid > 0) {
      spawnSync("kill", [String(pid)], { stdio: "ignore" });
    }
  }
  rmSync(vdePid, { force: true });
  log(`down (disks kept in ${state})`);
}

async function cmdClean(): Promise<void> {
  await cmdDown();
  rmSync(state, { recursive: true, force: true });
  log("clean");
}

function printUsage(): void {
  try {
    const lines = readFileSync(fileURLToPath(import.meta.url), "utf8").split("\n");
    const out: string[] = [];
    for (const line of lines) {
      if (line.startsWith("#!")) continue;
      if (line.startsWith("//")) out.push(line.replace(/^\/\/ ?/, ""));
      else if (out.length > 0) break;
    }
    if (out.length > 0) {
      console.log(out.join("\n"));
      return;
    }
  } catch {
    // Fall through to the short form.
  }
  console.log(`usage: ${arg0} build|up|walk|join|publish|api|edge|status|down|clean`);
}

async function main(): Promise<void> {
  mkdirSync(state, { recursive: true });
  const [cmd, ...args] = process.argv.slice(2);
  switch (cmd) {
    case "build":
      cmdBuild(args);
      break;
    case "up":
      await cmdUp();
      break;
    case "walk":
      await cmdWalk();
      break;
    case "join":
      await cmdJoin(args);
      break;
    case "publish":
      await cmdPublish();
      break;
    case "api":
      await cmdApi(args);
      break;
    case "edge":
      await cmdEdge(args);
      break;
    case "status":
      await cmdStatus();
      break;
    case "down":
      await cmdDown();
      break;
    case "clean":
      await cmdClean();
      break;
    case "-h":
    case "--help":
      printUsage();
      break;
    default:
      printUsage();
      process.exit(1);
  }
}

main().catch((e) => {
  die(e instanceof Error ? e.message : String(e));
});
