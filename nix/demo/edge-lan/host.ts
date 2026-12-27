// What the edge-lan demo asks this machine about its files and processes.
import { spawnSync } from "node:child_process";
import { readFileSync, statSync } from "node:fs";

export function isSocket(path: string): boolean {
  try {
    return statSync(path).isSocket();
  } catch {
    return false;
  }
}

export function fileNonEmpty(path: string): boolean {
  try {
    return statSync(path).size > 0;
  } catch {
    return false;
  }
}

export function pidAlive(pid: number): boolean {
  if (!Number.isInteger(pid) || pid <= 0) return false;
  return spawnSync("kill", ["-0", String(pid)], { stdio: "ignore" }).status === 0;
}

export function readPid(path: string): number {
  try {
    return Number(readFileSync(path, "utf8").trim());
  } catch {
    return NaN;
  }
}

export function tail(path: string, count: number): void {
  try { process.stderr.write(readFileSync(path, "utf8").trimEnd().split("\n").slice(-count).join("\n") + "\n"); } catch {}
}
