// Keeps the LAN's DHCP server (../lan-dhcp.ts) running beside the VMs.
import { spawn } from "node:child_process";
import { rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { pidAlive, readPid } from "./host.ts";

export function startDhcp(state: string, port: number): void {
  const pidFile = join(state, "dhcp.pid");
  if (pidAlive(readPid(pidFile))) return;
  const server = fileURLToPath(new URL("../lan-dhcp.ts", import.meta.url));
  const child = spawn(process.execPath, [server, String(port)], { detached: true, stdio: "ignore" });
  child.unref();
  writeFileSync(pidFile, `${child.pid}\n`);
}

export function stopDhcp(state: string): void {
  const pidFile = join(state, "dhcp.pid"), pid = readPid(pidFile);
  if (pidAlive(pid)) process.kill(pid);
  rmSync(pidFile, { force: true });
}
