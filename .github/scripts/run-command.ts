// Run a command for the release scripts: its output as text, and an error
// naming the command when it fails, unless `allowFail` asks for the status.

import { spawnSync } from "node:child_process";

export type Run = { status: number | null; stdout: string; stderr: string };

export function run(cmd: string[], opts: { input?: string; allowFail?: boolean; env?: Record<string, string> } = {}): Run {
  const p = spawnSync(cmd[0], cmd.slice(1), {
    input: opts.input,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
    env: { ...process.env, ...(opts.env ?? {}) },
  });
  if (p.error) throw p.error;
  if (p.status !== 0 && !opts.allowFail) {
    throw new Error(`${cmd.join(" ")} failed: ${(p.stderr || p.stdout).trim()}`);
  }
  return { status: p.status, stdout: p.stdout, stderr: p.stderr };
}
