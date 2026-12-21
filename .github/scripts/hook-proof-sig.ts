// Checking a hook proof's signature against the keys GitHub publishes for
// the pull request's author. Fetching is injectable so tests run offline.

import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import * as path from "node:path";

export type FetchJson = (url: string, token: string | null, timeoutMs: number) => Promise<unknown>;
export type SignatureResult = { ok: boolean; detail: string };
export type SignatureInput = {
  dir: string;
  format: string;
  key: string | null;
  login: string;
  token: string | null;
  fetchJson?: FetchJson;
  timeoutMs?: number;
};

enum Api {
  TimeoutMs = 10000,
}

const defaultFetchJson: FetchJson = async (url, token, timeoutMs) => {
  const headers: Record<string, string> = {
    Accept: "application/vnd.github+json",
    "User-Agent": "losos-hook-proof",
  };
  if (token) headers.Authorization = `Bearer ${token}`;
  const response = await fetch(url, { headers, signal: AbortSignal.timeout(timeoutMs) });
  if (!response.ok) throw new Error(`GitHub API ${response.status} for ${url}`);
  return response.json();
};

const oneLine = (text: string): string => text.replace(/\s+/g, " ").trim();

const normaliseKey = (key: string): string => key.trim().split(/\s+/).slice(0, 2).join(" ");

function recordOf(value: unknown): Record<string, unknown> | null {
  return typeof value === "object" && value !== null ? (value as Record<string, unknown>) : null;
}

async function fetchKeys(input: SignatureInput, pathname: string): Promise<unknown[]> {
  const fetchJson = input.fetchJson ?? defaultFetchJson;
  const url = `https://api.github.com/users/${encodeURIComponent(input.login)}/${pathname}`;
  const data = await fetchJson(url, input.token, input.timeoutMs ?? Api.TimeoutMs);
  if (!Array.isArray(data)) throw new Error(`unexpected response from ${url}`);
  return data;
}

function sshKeys(entries: unknown[]): string[] {
  const keys: string[] = [];
  for (const entry of entries) {
    const key = recordOf(entry)?.key;
    if (typeof key === "string" && key.trim() !== "") keys.push(key);
  }
  return keys;
}

async function verifySsh(input: SignatureInput): Promise<SignatureResult> {
  const signature = path.join(input.dir, "proof.sig");
  if (!existsSync(signature)) return { ok: false, detail: "proof.sig is missing" };
  const keys = sshKeys(await fetchKeys(input, "ssh_signing_keys"));
  if (keys.length === 0) return { ok: false, detail: `no SSH signing keys on GitHub for ${input.login}` };
  const tmp = mkdtempSync(path.join(tmpdir(), "losos-hook-proof-ssh."));
  try {
    const allowed = path.join(tmp, "allowed_signers");
    const lines = keys.map((key) => `${input.login} namespaces="losos-hook-proof" ${normaliseKey(key)}`);
    writeFileSync(allowed, `${lines.join("\n")}\n`);
    const result = spawnSync(
      "ssh-keygen",
      ["-Y", "verify", "-f", allowed, "-I", input.login, "-n", "losos-hook-proof", "-s", signature],
      { input: readFileSync(path.join(input.dir, "proof.json")), encoding: "utf8" },
    );
    if (result.status === 0) return { ok: true, detail: `signed by ${input.login}'s SSH key` };
    return { ok: false, detail: `ssh-keygen rejected the signature: ${oneLine(String(result.stderr ?? ""))}` };
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}

function gpgKeys(entries: unknown[]): string[] {
  const keys: string[] = [];
  const add = (value: unknown): void => {
    if (typeof value === "string" && value.trim() !== "") keys.push(value);
  };
  for (const entry of entries) {
    const record = recordOf(entry);
    if (record === null) continue;
    add(record.raw_key);
    if (Array.isArray(record.subkeys)) {
      for (const subkey of record.subkeys) add(recordOf(subkey)?.raw_key);
    }
  }
  return keys;
}

type GpgRun = { status: number | null; stdout: string; stderr: string };

function gpg(home: string, args: string[]): GpgRun {
  const result = spawnSync("gpg", ["--batch", "--homedir", home, ...args], {
    encoding: "utf8",
    env: { ...process.env, GNUPGHOME: home },
  });
  return { status: result.status, stdout: String(result.stdout ?? ""), stderr: String(result.stderr ?? "") };
}

function fingerprints(listing: string): Set<string> {
  const found = new Set<string>();
  for (const line of listing.split("\n")) {
    const fields = line.split(":");
    if (fields[0] === "fpr" && fields[9]) found.add(fields[9].toUpperCase());
  }
  return found;
}

function validSignature(stdout: string, imported: Set<string>): boolean {
  for (const line of stdout.split("\n")) {
    const fields = line.trim().split(/\s+/);
    if (fields[1] !== "VALIDSIG") continue;
    const fingerprint = (fields[2] ?? "").toUpperCase();
    const primary = (fields[11] ?? "").toUpperCase();
    if (imported.has(fingerprint) || imported.has(primary)) return true;
  }
  return false;
}

async function verifyOpenpgp(input: SignatureInput): Promise<SignatureResult> {
  const signature = path.join(input.dir, "proof.sig");
  if (!existsSync(signature)) return { ok: false, detail: "proof.sig is missing" };
  const keys = gpgKeys(await fetchKeys(input, "gpg_keys"));
  if (keys.length === 0) return { ok: false, detail: `no OpenPGP keys on GitHub for ${input.login}` };
  const home = mkdtempSync(path.join(tmpdir(), "losos-hook-proof-gpg."));
  try {
    mkdirSync(home, { recursive: true, mode: 0o700 });
    const importedKeys = path.join(home, "keys.asc");
    writeFileSync(importedKeys, `${keys.join("\n")}\n`);
    const imported = gpg(home, ["--import", importedKeys]);
    if (imported.status !== 0) {
      return { ok: false, detail: `gpg could not import the keys: ${oneLine(imported.stderr)}` };
    }
    const known = fingerprints(gpg(home, ["--with-colons", "--list-keys"]).stdout);
    const verified = gpg(home, ["--status-fd", "1", "--verify", signature, path.join(input.dir, "proof.json")]);
    if (verified.status !== 0) {
      return { ok: false, detail: `gpg rejected the signature: ${oneLine(verified.stderr)}` };
    }
    if (!validSignature(verified.stdout, known)) {
      return { ok: false, detail: "gpg produced no VALIDSIG for a key on GitHub" };
    }
    return { ok: true, detail: `signed by ${input.login}'s OpenPGP key` };
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
}

export async function verifyProofSignature(input: SignatureInput): Promise<SignatureResult> {
  if (input.format === "ssh") return verifySsh(input);
  if (input.format === "openpgp") return verifyOpenpgp(input);
  return { ok: false, detail: `unknown signer format: ${input.format || "missing"}` };
}
