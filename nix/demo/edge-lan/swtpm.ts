// The virtual TPM of a box installed from the ISO: the installer enrols the
// disk key into it, so the installed box unlocks with no passphrase. The same
// state directory serves the install and every boot.
import { spawnSync } from "node:child_process";
import { mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { isSocket, pidAlive, readPid, tail } from "./host.ts";
import { runTool } from "./tools.ts";
import { die, sleep } from "./ui.ts";

// Starts box N's TPM unless it runs, and returns QEMU's arguments for it.
export async function tpmArgs(tpmDir: string, n: number): Promise<string[]> {
  mkdirSync(tpmDir, { recursive: true });
  const sock = join(tpmDir, "swtpm-sock"), pidFile = join(tpmDir, "swtpm.pid"), logFile = join(tpmDir, "swtpm.log");
  if (!isSocket(sock) || !pidAlive(readPid(pidFile))) {
    const stale = readPid(pidFile);
    if (pidAlive(stale)) spawnSync("kill", [String(stale)], { stdio: "ignore" });
    rmSync(sock, { force: true });
    rmSync(pidFile, { force: true });
    runTool(
      "swtpm", "socket", "--tpm2", "--tpmstate", `dir=${tpmDir}`,
      "--ctrl", `type=unixio,path=${sock}`, "--pid", `file=${pidFile}`,
      "--log", `file=${logFile}`, "-d",
    );
  }
  let ready = false;
  for (let i = 0; i < 50; i++) {
    if (isSocket(sock) && pidAlive(readPid(pidFile))) { ready = true; break; }
    await sleep(100);
  }
  if (!ready) { tail(logFile, 40); die(`swtpm for box ${n} did not start; see ${logFile}`); }
  return ["-chardev", `socket,id=chrtpm,path=${sock}`, "-tpmdev", "emulator,id=tpm0,chardev=chrtpm", "-device", "tpm-tis,tpmdev=tpm0"];
}
