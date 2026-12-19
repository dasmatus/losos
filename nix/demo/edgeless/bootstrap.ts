#!/usr/bin/env bun
// LosOS edgeless mesh demo: stage one.
//
//   curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/v0.8.0/nix/demo/edgeless/bootstrap.ts | bun run -
//
// Surveys this Linux/x86_64 machine, resolves the newest tagged LosOS
// release, writes stage2.ts under ~/.local/share/losos-edgeless-demo, and
// runs the real two-node edgeless test. Only --host-mdns needs root.
//
// Options (after `bun run -` when piped):
//   --pause        wait for Enter at each presenter step
//   --host-mdns    join the host to the VM LAN for boxa.local and boxb.local
//   --write-only   write stage two and stop
//   --dir DIR      demo state (default ~/.local/share/losos-edgeless-demo)
//   --ref REF      LosOS release tag or local path (default newest release)
//
// Stage two takes build, demo, down, host-mdns-off and clean. Environment:
// LOSOS_DEMO_DIR, LOSOS_FLAKE, LOSOS_DEMO_HOST_MDNS=1 and LOSOS_NIX_ARGS.
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { cpus, homedir } from "node:os";
import { join, resolve } from "node:path";
type Release = { draft?: boolean; tag_name?: string };
const releasePattern = /^v(\d+)\.(\d+)\.(\d+)$/;
export function newestReleaseTag(releases: Release[]): string | null {
  let best: string | null = null;
  let bestVersion = [-1, -1, -1];
  for (const release of releases) {
    const match = typeof release.tag_name === "string" ? releasePattern.exec(release.tag_name) : null;
    if (release.draft || !match) continue;
    const version = match.slice(1, 4).map(Number);
    const cmp = version[0] - bestVersion[0] || version[1] - bestVersion[1] || version[2] - bestVersion[2];
    if (best === null || cmp > 0) {
      best = release.tag_name ?? null;
      bestVersion = version;
    }
  }
  return best;
}
export function checkFlakeRef(ref: string): string | null {
  if (ref.startsWith("/") || ref.startsWith(".") || ref.startsWith("path:")) return null;
  const prefix = "github:dasmatus/losos/";
  if (ref.startsWith(prefix) && releasePattern.test(ref.slice(prefix.length))) return null;
  return `flake ref "${ref}" must name a tagged release (github:dasmatus/losos/vX.Y.Z) or a local path (., /, path:)`;
}
const env = process.env as Record<string, string | undefined>;
const HELP = `LosOS edgeless mesh demo

  curl -fsSL https://raw.githubusercontent.com/dasmatus/losos/v0.8.0/nix/demo/edgeless/bootstrap.ts | bun run -

Boots two complete edgeless appliances, claims their owners, shares a real
file over mDNS discovery and pinned mesh keys, then proves key rotation is
refused in both directions. This runs the actual losos-edgeless-mesh test.

Options:
  --pause        wait for Enter at each presenter step
  --host-mdns    make vde-tap77 as root so this host resolves the VMs' .local names
  --write-only   survey and write stage2.ts, but do not build or boot anything
  --dir DIR      default ~/.local/share/losos-edgeless-demo
  --ref REF      release tag (github:dasmatus/losos/vX.Y.Z) or local path
  -h, --help     show this help

After writing stage two:
  bun stage2.ts          build and run the demo
  bun stage2.ts build    build the real test driver only
  bun stage2.ts demo     build and run the demo
  bun stage2.ts down     report any active walk; otherwise remove an owned tap
  bun stage2.ts clean    remove only this demo's files; preserves unknown files

Nix and Bun are required. KVM is strongly recommended. Nothing needs root
except --host-mdns, which uses sudo, doas or run0 (or LOSOS_DEMO_SU).`;
function say(...lines: string[]): void {
  console.log(...lines);
}
function die(message: string): never {
  process.stderr.write(`losos-edgeless-demo: ${message}\n`);
  process.exit(1);
}
function row(label: string, value: string, note = ""): void {
  say(`  ${label.padEnd(10)} ${value.padEnd(38)} ${note}`);
}
function run(cmd: string, args: string[]): string {
  return spawnSync(cmd, args, { encoding: "utf8" }).stdout?.trim() ?? "";
}
function exists(path: string): boolean {
  return spawnSync("test", ["-e", path]).status === 0;
}
async function newestReleaseFlake(): Promise<string> {
  let releases: unknown;
  try {
    const response = await fetch("https://api.github.com/repos/dasmatus/losos/releases", {
      headers: { "User-Agent": "losos-edgeless-demo", "Accept": "application/vnd.github+json" },
    });
    if (!response.ok) die(`GitHub releases answered HTTP ${response.status}`);
    releases = await response.json();
  } catch (error) {
    die(`could not fetch GitHub releases (${(error as Error).message})`);
  }
  const tag = Array.isArray(releases) ? newestReleaseTag(releases as Release[]) : null;
  if (!tag) die("no tagged vX.Y.Z release found for dasmatus/losos; pass --ref github:dasmatus/losos/<tag> or a local path");
  return `github:dasmatus/losos/${tag}`;
}
async function main(): Promise<void> {
  let dir = env.LOSOS_DEMO_DIR ?? join(env.XDG_DATA_HOME ?? join(homedir(), ".local", "share"), "losos-edgeless-demo");
  let flake = env.LOSOS_FLAKE ?? "";
  const nixArgs = env.LOSOS_NIX_ARGS ?? "";
  let pause = false;
  let writeOnly = false;
  let hostMdns = env.LOSOS_DEMO_HOST_MDNS === "1";
  const argv = process.argv.slice(2);
  for (let i = 0; i < argv.length; i++) {
    const arg = argv[i];
    if (arg === "--pause") pause = true;
    else if (arg === "--host-mdns") hostMdns = true;
    else if (arg === "--write-only") writeOnly = true;
    else if (arg === "--dir") {
      if (i + 1 >= argv.length) die("--dir needs a folder");
      dir = argv[++i];
    } else if (arg === "--ref") {
      if (i + 1 >= argv.length) die("--ref needs a flake reference");
      flake = argv[++i];
    } else if (arg === "-h" || arg === "--help") {
      say(HELP);
      process.exit(0);
    } else die(`unknown option ${arg} (try --help)`);
  }
  if (!flake) flake = await newestReleaseFlake();
  const refError = checkFlakeRef(flake);
  if (refError) die(refError);
  say("LosOS edgeless mesh demo");
  say("");
  say("This machine:");
  const osType = run("uname", ["-s"]);
  const architecture = run("uname", ["-m"]);
  if (osType !== "Linux") die(`the demo runs its VMs on Linux; this is ${osType || "unknown"}`);
  if (architecture !== "x86_64") die(`LosOS is built for x86_64; this is ${architecture}`);
  row("system", `${osType} ${architecture}`, "ok");
  const kvm = spawnSync("test", ["-r", "/dev/kvm"]).status === 0 && spawnSync("test", ["-w", "/dev/kvm"]).status === 0;
  row("KVM", kvm ? "/dev/kvm" : exists("/dev/kvm") ? "present but not usable" : "none", kvm ? "ok" : "software emulation will be slow");
  row("processors", String(Math.max(1, cpus().length)));
  const procMem = readFileSync("/proc/meminfo", "utf8");
  function memKb(name: string): number {
    const match = procMem.match(new RegExp(`^${name}:\\s+(\\d+) kB`, "m"));
    return match ? Number(match[1]) : 0;
  }
  const memGib = Math.floor(memKb("MemTotal") / 1048576);
  const availableGib = Math.floor(memKb("MemAvailable") / 1048576);
  // Two appliances at 4 GiB each plus QEMU and the driver; less free memory
  // fails later at a box's boot deadline (observed at 6 GiB, passed at 12).
  const enoughMemory = availableGib >= 10;
  row("memory", `${memGib} GiB, ${availableGib} GiB available`, enoughMemory ? "ok" : "10 GiB free needed");
  dir = resolve(dir);
  if (dir === "/" || dir === homedir()) die(`refusing to use ${dir} as the demo folder`);
  mkdirSync(dir, { recursive: true });
  function dfGbFree(path: string): number {
    const result = spawnSync("df", ["-Pk", path], { encoding: "utf8" });
    if (result.status !== 0) return 0;
    const columns = (result.stdout?.split("\n")[1] ?? "").split(/\s+/);
    const free = Number(columns[3]);
    return Number.isFinite(free) ? Math.floor(free / 1e6) : 0;
  }
  const diskGb = dfGbFree(dir);
  const storeGb = exists("/nix/store") ? dfGbFree("/nix/store") : diskGb;
  row("disk", `${diskGb} GB free in ${dir}`, diskGb >= 20 ? "ok" : "20 GB recommended");
  if (storeGb !== diskGb) row("", `${storeGb} GB free for /nix/store`, storeGb >= 20 ? "ok" : "20 GB recommended");
  let nix = "";
  for (const candidate of ["nix", "/nix/var/nix/profiles/default/bin/nix"]) {
    const found = candidate === "nix" ? run("which", ["nix"]) : exists(candidate) ? candidate : "";
    if (found) {
      nix = found;
      break;
    }
  }
  if (nix) row("Nix", run(nix, ["--version"]).split("\n")[0] ?? "", "ok");
  else {
    row("Nix", "not installed", "needed");
    say("");
    say("Install Nix, open a new terminal, and run the one-liner again:");
    say("  sh <(curl -L https://nixos.org/nix/install) --daemon");
    process.exit(1);
  }
  let mdnsHost = "";
  if (run("ps", ["-e", "-o", "comm="]).split("\n").some((name) => name.trim() === "avahi-daemon")) mdnsHost = "avahi";
  else {
    const status = spawnSync("resolvectl", ["status"], { encoding: "utf8" });
    if (status.status === 0 && (status.stdout ?? "").includes("+mDNS")) mdnsHost = "resolved";
  }
  let mdnsNss = false;
  try { mdnsNss = /^hosts:.*?[\t ](mdns[46]?(_minimal)?|resolve)([\t ]|$)/m.test(readFileSync("/etc/nsswitch.conf", "utf8")); } catch {}
  let suCmd = env.LOSOS_DEMO_SU ?? "";
  if (!suCmd && run("id", ["-u"]) === "0") suCmd = "none";
  if (!suCmd) suCmd = ["sudo", "doas", "run0"].find((candidate) => run("which", [candidate])) ?? "";
  row("mDNS", mdnsHost ? `${mdnsHost}${mdnsNss ? ", NSS enabled" : ", no NSS integration"}` : "none", hostMdns ? "host tap requested" : "VM-to-VM discovery needs no host service");
  if (hostMdns && (!mdnsHost || !mdnsNss || !suCmd)) {
    const missing = [!mdnsHost ? "an mDNS responder" : "", !mdnsNss ? "mDNS NSS integration" : "", !suCmd ? "sudo, doas or run0" : ""].filter(Boolean).join(", ");
    say(`--host-mdns needs ${missing}; continuing without the host tap.`);
    hostMdns = false;
  }
  say("");
  if (!enoughMemory) {
    say(`Two complete edgeless appliances need about 10 GiB of free memory; this machine has ${availableGib} GiB available now.`);
    say("Stop other builds or VMs, or use a machine with more memory, then run this again.");
    process.exit(1);
  }
  function nixf(...args: string[]): string {
    const extra = nixArgs ? nixArgs.trim().split(/\s+/) : [];
    const result = spawnSync(nix, ["--extra-experimental-features", "nix-command flakes", ...extra, ...args], { encoding: "utf8" });
    if (result.status !== 0) die(result.stderr?.trim() || `nix ${args.join(" ")} failed`);
    return result.stdout ?? "";
  }
  say(`Looking up ${flake} ...`);
  try {
    nixf("flake", "metadata", "--json", flake);
  } catch (error) {
    die(`could not read flake ${flake} (${(error as Error).message})`);
  }
  say(`Using ${flake}`);
  say("");
  const stamp = new Date().toISOString();
  const stage2Path = join(dir, "stage2.ts");
  const markerPath = join(dir, ".losos-edgeless-demo.json");
  const SHEBANG = `#!/usr/bin/env bun
// LosOS edgeless mesh demo: stage two, written ${stamp}.
//   bun ${stage2Path} [build|demo|down|host-mdns-off|clean]
// The pinned choices follow. The driver stops both VMs after every walk.
`;
  const BODY = String.raw`
import { spawn, spawnSync } from "node:child_process";
import { closeSync, existsSync, mkdirSync, openSync, readFileSync, rmSync, rmdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const flake = {{FLAKE}};
const dir = {{DIR}};
const nix = {{NIX}};
const nixArgs = {{NIXARGS}};
const kvm = {{KVM}};
const pause = {{PAUSE}};
const hostMdns = {{HOSTMDNS}};
const mdnsHost = {{MDNSHOST}};
const suCmd = {{SUCMD}};
const stage2Path = {{STAGE2}};
const markerPath = {{MARKER}};
const rerun = "bun " + stage2Path;
const tap = "vde-tap77";
const tapAddress = "192.168.77.254/24";
const tapMarker = join(dir, "tap-owned");
const pidPath = join(dir, "driver.json");
const driverExecutable = join(dir, "driver", "bin", "nixos-test-driver");
function log(...parts: string[]): void {
  process.stderr.write("\x1b[1;36m[" + new Date().toTimeString().slice(0, 8) + "]\x1b[0m " + parts.join(" ") + "\n");
}
function die(message: string): never {
  process.stderr.write("\x1b[1;31merror:\x1b[0m " + message + "\n");
  process.exit(1);
}
mkdirSync(dir, { recursive: true });
function nixArguments(args: string[]): string[] {
  return ["--extra-experimental-features", "nix-command flakes", ...(nixArgs ? nixArgs.trim().split(/\s+/) : []), ...args];
}
function nixf(...args: string[]): string {
  const result = spawnSync(nix, nixArguments(args), { encoding: "utf8" });
  if (result.status !== 0) die(result.stderr?.trim() || ("nix " + args.join(" ") + " failed"));
  return result.stdout ?? "";
}
function buildDriver(): void {
  if (runningDriver()) die("the demo is already running; let its driver finish before rebuilding it");
  log("building the actual two-node edgeless test driver (the first build can take tens of minutes)");
  const result = spawnSync(nix, nixArguments(["build", "-L", "-o", join(dir, "driver"), flake + "#checks.x86_64-linux.losos-edgeless-mesh.driver"]), { stdio: "inherit" });
  if (result.status !== 0) die("the edgeless test driver build failed with exit " + (result.status ?? 1));
}
function asRoot(args: string[]): void {
  const result = suCmd === "none"
    ? spawnSync(args[0], args.slice(1), { stdio: "inherit" })
    : spawnSync(suCmd, args, { stdio: "inherit" });
  if (result.status !== 0) die("privileged command failed: " + args.join(" "));
}
function ipCmd(): string {
  const found = spawnSync("which", ["ip"], { encoding: "utf8" });
  if (found.status === 0 && found.stdout?.trim()) return found.stdout.trim();
  const output = nixf("build", "--no-link", "--print-out-paths", "nixpkgs#iproute2^out").trim().split("\n");
  return join(output.at(-1) ?? "", "bin", "ip");
}
function hostMdnsUp(): void {
  if (!hostMdns) return;
  const ip = ipCmd();
  if (existsSync("/sys/class/net/" + tap)) {
    const show = spawnSync(ip, ["-o", "-4", "addr", "show", "dev", tap], { encoding: "utf8" });
    if (!(show.stdout ?? "").includes("inet " + tapAddress + " ")) die(tap + " already exists without " + tapAddress + "; refusing to change it");
    log("using the existing " + tap + "; clean will leave it in place");
    return;
  }
  log("making " + tap + " at " + tapAddress + " for host mDNS" + (suCmd !== "none" ? " (" + suCmd + " may ask for your password)" : ""));
  asRoot([ip, "tuntap", "add", "dev", tap, "mode", "tap", "user", String(process.getuid())]);
  writeFileSync(tapMarker, String(process.getuid()) + "\n", { mode: 0o600 });
  try {
    asRoot([ip, "addr", "add", tapAddress, "dev", tap]);
    asRoot([ip, "link", "set", tap, "up"]);
  } catch (error) {
    hostMdnsOff();
    throw error;
  }
}
async function hostMdnsLink(): Promise<void> {
  if (!(hostMdns && mdnsHost === "resolved")) return;
  for (let i = 0; i < 120; i++) {
    try {
      if (readFileSync("/sys/class/net/" + tap + "/carrier", "utf8").trim() === "1") {
        const result = suCmd === "none"
          ? spawnSync("resolvectl", ["mdns", tap, "yes"], { stdio: "inherit" })
          : spawnSync(suCmd, ["resolvectl", "mdns", tap, "yes"], { stdio: "inherit" });
        if (result.status !== 0) log("could not enable mDNS on " + tap + "; run as root: resolvectl mdns " + tap + " yes");
        return;
      }
    } catch {
      return;
    }
    await Bun.sleep(1000);
  }
  log(tap + " did not come up; host .local lookup may not work");
}
function hostMdnsReport(): void {
  if (!hostMdns) return;
  for (const name of ["boxa", "boxb"]) {
    const result = spawnSync("getent", ["ahostsv4", name + ".local"], { encoding: "utf8" });
    const address = (result.stdout ?? "").split("\n")[0]?.split(/\s+/)[0] ?? "";
    if (address) log("this host resolves " + name + ".local to " + address + ": https://" + name + ".local/");
    else log("this host does not resolve " + name + ".local; check NSS, the firewall and UDP 5353 on " + tap);
  }
}
function hostMdnsOff(): void {
  if (!existsSync(tapMarker)) {
    if (hostMdns && existsSync("/sys/class/net/" + tap)) log("leaving pre-existing " + tap + " untouched");
    return;
  }
  if (existsSync("/sys/class/net/" + tap)) {
    asRoot([ipCmd(), "link", "del", tap]);
    log("removed demo-owned " + tap);
  }
  rmSync(tapMarker, { force: true });
}
function runningDriver(): number {
  if (!existsSync(pidPath)) return 0;
  try {
    const state = JSON.parse(readFileSync(pidPath, "utf8")) as { pid?: number; executable?: string };
    if (!state.pid || state.executable !== driverExecutable) return 0;
    const command = readFileSync("/proc/" + state.pid + "/cmdline", "utf8").replaceAll("\0", " ");
    if (command.includes(driverExecutable) && command.includes("--no-interactive")) return state.pid;
  } catch {
    // A finished driver or stale/unreadable state is not a running VM.
  }
  return 0;
}
function alive(pid: number): boolean {
  return spawnSync("kill", ["-0", String(pid)], { stdio: "ignore" }).status === 0;
}
function readEnter(): void {
  spawnSync("sh", ["-c", "read -r _ < /dev/tty"], { stdio: ["ignore", "ignore", "ignore"] });
}
async function presenter(rec: string, pid: number, interactive: boolean): Promise<void> {
  let seen = 0;
  let reported = false;
  while (alive(pid)) {
    const timeline = join(rec, "timeline.jsonl");
    const lines = existsSync(timeline) ? readFileSync(timeline, "utf8").split("\n").filter(Boolean) : [];
    for (; seen < lines.length; seen++) {
      let caption = "Edgeless demo step " + (seen + 1);
      try {
        caption = (JSON.parse(lines[seen]) as { caption?: string }).caption ?? caption;
      } catch {
        // The next pass sees a line still being appended in full.
        seen--;
        break;
      }
      if (!reported) {
        hostMdnsReport();
        reported = true;
      }
      if (interactive) {
        process.stderr.write("\n\x1b[1m" + caption + "\x1b[0m\n");
        process.stderr.write("  Box A: https://" + (hostMdns ? "boxa.local" : "127.0.0.1:18081") + "/  Box B: https://" + (hostMdns ? "boxb.local" : "127.0.0.1:18082") + "/\n");
        process.stderr.write("  Credentials: " + join(rec, "credentials.txt") + "\n  Press Enter for the next step. ");
        readEnter();
        writeFileSync(join(rec, "ack-" + (seen + 1)), "", { mode: 0o600 });
      }
    }
    await Bun.sleep(500);
  }
}
async function runDemo(): Promise<void> {
  if (runningDriver()) die("the demo is already running under PID " + runningDriver() + "; stop its walk before starting another");
  buildDriver();
  const out = join(dir, "out");
  const rec = join(dir, "rec");
  const logPath = join(dir, "demo.log");
  rmSync(out, { recursive: true, force: true });
  rmSync(rec, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  mkdirSync(rec, { recursive: true });
  hostMdnsUp();
  log("starting the real two-appliance walk (" + (kvm ? "a few minutes with KVM" : "considerably longer under software emulation") + ")");
  log("full output: " + logPath);
  const logFd = openSync(logPath, "w");
  const child = spawn(driverExecutable, ["--no-interactive", "-o", out], {
    cwd: out,
    env: { ...process.env, LOSOS_EDGELESS_DEMO_DIR: rec, LOSOS_EDGELESS_DEMO_PAUSE: pause && existsSync("/dev/tty") ? "1" : "0" },
    stdio: ["ignore", logFd, logFd],
  });
  closeSync(logFd);
  if (!child.pid) die("could not start the NixOS test driver");
  writeFileSync(pidPath, JSON.stringify({ pid: child.pid, executable: driverExecutable }) + "\n", { mode: 0o600 });
  const interactive = pause && existsSync("/dev/tty");
  if (pause && !interactive) log("--pause needs /dev/tty; running without pauses");
  const forwardSignal = (signal: NodeJS.Signals) => child.kill(signal);
  process.once("SIGINT", () => forwardSignal("SIGINT"));
  process.once("SIGTERM", () => forwardSignal("SIGTERM"));
  const link = hostMdnsLink();
  const narration = presenter(rec, child.pid, interactive);
  const code = await new Promise<number>((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", (exitCode, signal) => resolve(exitCode ?? (signal ? 1 : 0)));
  });
  await Promise.all([link, narration]);
  rmSync(pidPath, { force: true });
  if (code === 0) {
    log("the complete edgeless walk passed and the driver stopped both VMs");
    log("credentials and presenter instructions remain in " + rec + " until the next run or clean");
  } else {
    spawnSync("tail", ["-n", "40", logPath], { stdio: "inherit" });
    die("the demo failed with exit " + code + "; the driver stopped its VMs. Full log: " + logPath);
  }
}
function down(): void {
  const pid = runningDriver();
  if (pid) {
    log("the walk is still running under driver PID " + pid + "; press Ctrl+C in its terminal. The driver owns and stops both VMs.");
    return;
  }
  hostMdnsOff();
  log("no persistent VMs: the NixOS test driver stopped them when the last walk ended");
}
function clean(): void {
  if (runningDriver()) die("refusing to clean while the driver is running; let it stop both VMs first");
  if (!existsSync(markerPath)) die("refusing to clean " + dir + ": its LosOS edgeless demo marker is missing");
  const marker = JSON.parse(readFileSync(markerPath, "utf8")) as { version?: number };
  if (marker.version !== 1) die("refusing to clean a folder with an unknown demo marker");
  hostMdnsOff();
  for (const name of ["driver", "out", "rec", "demo.log", "driver.json", "tap-owned"]) {
    rmSync(join(dir, name), { recursive: true, force: true });
  }
  rmSync(stage2Path, { force: true });
  rmSync(markerPath, { force: true });
  try {
    rmdirSync(dir);
    log("removed the demo folder " + dir);
  } catch {
    log("removed only demo-owned files; kept " + dir + " because it contains other files");
  }
}
const command = process.argv[2] ?? "run";
if (command === "build") buildDriver();
else if (command === "demo" || command === "run") await runDemo();
else if (command === "down") down();
else if (command === "host-mdns-off") hostMdnsOff();
else if (command === "clean") clean();
else if (command === "--help" || command === "-h") log("usage: " + rerun + " [build|demo|down|host-mdns-off|clean]");
else die("usage: " + rerun + " [build|demo|down|host-mdns-off|clean]");
`;
  const substitutions: Record<string, string> = {
    "{{FLAKE}}": JSON.stringify(flake),
    "{{DIR}}": JSON.stringify(dir),
    "{{NIX}}": JSON.stringify(nix),
    "{{NIXARGS}}": JSON.stringify(nixArgs),
    "{{KVM}}": JSON.stringify(kvm),
    "{{PAUSE}}": JSON.stringify(pause),
    "{{HOSTMDNS}}": JSON.stringify(hostMdns),
    "{{MDNSHOST}}": JSON.stringify(mdnsHost),
    "{{SUCMD}}": JSON.stringify(suCmd),
    "{{STAGE2}}": JSON.stringify(stage2Path),
    "{{MARKER}}": JSON.stringify(markerPath),
  };
  let stage2 = BODY;
  for (const [placeholder, value] of Object.entries(substitutions)) {
    stage2 = stage2.split(placeholder).join(value);
  }
  writeFileSync(stage2Path, SHEBANG + stage2, { mode: 0o755 });
  writeFileSync(markerPath, JSON.stringify({ version: 1, stage2: "stage2.ts", flake }, null, 2) + "\n", { mode: 0o600 });
  say(`Wrote ${stage2Path}.`);
  if (writeOnly) {
    say(`Run it with: bun ${stage2Path}`);
    process.exit(0);
  }
  say("");
  const child = spawn(process.execPath, [stage2Path], { stdio: "inherit" });
  child.once("error", (error) => die(error.message));
  child.once("exit", (code) => process.exit(code ?? 1));
}
if (import.meta.main) main().catch((error) => die(error instanceof Error ? error.message : String(error)));
