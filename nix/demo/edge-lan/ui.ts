// Small shared output helpers for the edge-lan demo's scripts.
export function log(...parts: string[]): void {
  const stamp = new Date().toTimeString().slice(0, 8);
  process.stderr.write(`\x1b[1;36m[${stamp}]\x1b[0m ${parts.join(" ")}\n`);
}

export function die(message: string): never {
  process.stderr.write(`\x1b[1;31merror:\x1b[0m ${message}\n`);
  process.exit(1);
}

export function sleep(ms: number): Promise<void> {
  return new Promise((resolveSleep) => setTimeout(resolveSleep, ms));
}
