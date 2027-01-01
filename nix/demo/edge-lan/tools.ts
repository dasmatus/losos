// Runtime tools for the edge-lan demo: system binaries first, and a nixpkgs
// fallback only for a tool that is missing and only when Nix is installed.
// The LosOS flake is never evaluated.
import { spawnSync } from "node:child_process";
import { accessSync, chmodSync, constants as fsConstants, copyFileSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { die } from "./ui.ts";

enum Packages {
  Qemu = "qemu",
  Swtpm = "swtpm",
  Curl = "curl",
}

function packageOf(cmd: string): string {
  if (cmd === "qemu-system-x86_64" || cmd === "qemu-img") return Packages.Qemu;
  if (cmd === "swtpm") return Packages.Swtpm;
  if (cmd === "curl") return Packages.Curl;
  return cmd;
}

export function have(cmd: string): boolean {
  return spawnSync("sh", ["-c", `command -v ${cmd}`], { stdio: "ignore" }).status === 0;
}

type Invocation = { file: string; prefix: string[] };
function invocation(cmd: string): Invocation {
  if (have(cmd)) return { file: cmd, prefix: [] };
  const pkg = packageOf(cmd);
  if (!have("nix")) die(`missing ${cmd}; install ${pkg} or put Nix on the PATH for the nix shell fallback`);
  return { file: "nix", prefix: ["shell", `nixpkgs#${pkg}`, "-c", cmd] };
}

export function runTool(cmd: string, ...args: string[]): void {
  const inv = invocation(cmd);
  const p = spawnSync(inv.file, [...inv.prefix, ...args], { stdio: "inherit" });
  if (p.error) die(`${cmd}: ${p.error.message}`);
  if (p.status !== 0) die(`${cmd} failed (${p.status ?? "signal"})`);
}

export function toolOutput(cmd: string, ...args: string[]): string {
  const inv = invocation(cmd);
  const p = spawnSync(inv.file, [...inv.prefix, ...args], {
    encoding: "utf8",
    stdio: ["ignore", "pipe", "inherit"],
  });
  if (p.error || p.status !== 0) return "";
  return (p.stdout ?? "").trim();
}

type Firmware = { code?: string; vars?: string; bios?: string };

function standardFirmware(): Firmware | null {
  const pairs = [
    ["/usr/share/OVMF/OVMF_CODE_4M.fd", "/usr/share/OVMF/OVMF_VARS_4M.fd"],
    ["/usr/share/OVMF/OVMF_CODE.fd", "/usr/share/OVMF/OVMF_VARS.fd"],
    ["/usr/share/edk2/x64/OVMF_CODE.fd", "/usr/share/edk2/x64/OVMF_VARS.fd"],
    ["/usr/share/edk2-ovmf/x64/OVMF_CODE.fd", "/usr/share/edk2-ovmf/x64/OVMF_VARS.fd"],
  ];
  for (const [code, vars] of pairs) {
    if (existsSync(code) && existsSync(vars)) return { code, vars };
  }
  if (existsSync("/usr/share/qemu/OVMF.fd")) return { bios: "/usr/share/qemu/OVMF.fd" };
  return null;
}

function nixFirmware(): Firmware {
  if (!have("nix")) die("no OVMF firmware found; install OVMF/edk2-ovmf or Nix");
  const p = spawnSync(
    "nix",
    ["shell", "nixpkgs#OVMF", "-c", "sh", "-c", 'printf "%s" "$PATH"'],
    { encoding: "utf8" },
  );
  if (p.error || p.status !== 0) {
    die(`nix shell nixpkgs#OVMF failed${p.error ? `: ${p.error.message}` : ""}`);
  }
  for (const entry of (p.stdout ?? "").split(":")) {
    const root = dirname(entry);
    const code = join(root, "fv", "OVMF_CODE.fd");
    const vars = join(root, "fv", "OVMF_VARS.fd");
    if (existsSync(code) && existsSync(vars)) return { code, vars };
  }
  die("nix shell nixpkgs#OVMF gave no OVMF_CODE.fd/OVMF_VARS.fd under fv/");
}

// QEMU's arguments for UEFI, with this VM's own variables kept at `vars`.
export function firmwareArgs(vars: string): string[] {
  const fw = standardFirmware() ?? nixFirmware();
  if (fw.bios) return ["-bios", fw.bios];
  if (!existsSync(vars)) {
    copyFileSync(fw.vars as string, vars);
    chmodSync(vars, 0o644);
  }
  return [
    "-drive", `if=pflash,format=raw,unit=0,readonly=on,file=${fw.code}`,
    "-drive", `if=pflash,format=raw,unit=1,file=${vars}`,
  ];
}

export function haveKvm(): boolean {
  try {
    accessSync("/dev/kvm", fsConstants.W_OK);
    return true;
  } catch {
    return false;
  }
}

export const accelArgs = haveKvm() ? ["-enable-kvm", "-cpu", "host"] : ["-cpu", "max"];
