// Keeps the LAN's DHCP server (../lan-dhcp.py) running beside the VMs.
import { spawn } from "node:child_process";
import { rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { pidAlive, readPid } from "./host.ts";
import { have } from "./tools.ts";
import { die } from "./ui.ts";

export function startDhcp(state: string, port: number): void {
  const pidFile = join(state, "dhcp.pid");
  if (pidAlive(readPid(pidFile))) return;
  if (!have("python3")) die("python3 is required to run lan-dhcp.py");
  const server = fileURLToPath(new URL("../lan-dhcp.py", import.meta.url));
  const child = spawn("python3", [server, String(port)], { detached: true, stdio: "ignore" });
  child.unref();
  writeFileSync(pidFile, `${child.pid}\n`);
}

export function stopDhcp(state: string): void {
  const pidFile = join(state, "dhcp.pid"), pid = readPid(pidFile);
  if (pidAlive(pid)) process.kill(pid);
  rmSync(pidFile, { force: true });
}
