// The per-check records run() keeps: a later step turns them into a signed
// proof of what the hooks ran and what each check's log hashed to.

import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

/** One check run() has handled: its name, how it ended, the exit code
 *  (null when skipped or cached), how long it took in milliseconds, and
 *  the SHA-256 hex digest of its log file (null when skipped or cached).
 *  A later step puts these into a signed proof; recorded for now. */
export type HookRecord = {
  name: string;
  status: "passed" | "failed" | "skipped" | "cached";
  exit: number | null;
  durationMs: number;
  outputSha256: string | null;
};

/** Every check run() has handled since hookStart(), in completion order. */
export const hookRecords: HookRecord[] = [];

/** The SHA-256 hex digest of a file's bytes. */
export function sha256File(file: string): string {
  return createHash("sha256").update(readFileSync(file)).digest("hex");
}
