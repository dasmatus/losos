// Checking locally that the developer's signing key is uploaded to GitHub as
// a Signing key, so CI can verify the hook proof. Lookup and fetch are
// injectable so tests run offline.

import { spawnSync } from "node:child_process";
import type { SignerRecord } from "./proof-sign.ts";

export type FetchJson = (url: string, token: string | null, timeoutMs: number) => Promise<unknown>;

export type GithubDeps = {
  username?: string | null;
  token?: string | null;
  timeoutMs?: number;
  remote?: string;
  resolveUsername?: () => Promise<string | null>;
  resolveToken?: () => Promise<string | null>;
  fetchJson?: FetchJson;
};

export type GithubCheckResult =
  | { status: "present" }
  | { status: "missing"; message: string }
  | { status: "degraded"; message: string };

function capture(argv: string[], timeoutMs: number): string | null {
  const p = spawnSync(argv[0], argv.slice(1), {
    encoding: "utf8",
    timeout: timeoutMs,
    stdio: ["ignore", "pipe", "pipe"],
  });
  if (p.status !== 0) return null;
  return String(p.stdout ?? "").trim();
}

/** Parse the owner out of a GitHub remote URL, or null when not GitHub. */
export function githubOwner(url: string): string | null {
  const m = url
    .trim()
    .match(/^(?:[a-z+]+:\/\/)?(?:[^@/\s]+@)?github\.com(?::\d+)?[:/]([^/\s]+)\/[^/\s]+?(?:\.git)?\/?$/i);
  return m ? m[1] : null;
}

/** Resolve the GitHub login: gh, git config github.user, then the remote. */
export async function resolveGithubUsername(remote = "origin", timeoutMs = 5000): Promise<string | null> {
  const gh = capture(["gh", "api", "user", "--jq", ".login"], timeoutMs);
  const ghLogin = gh?.split(/\r?\n/)[0]?.trim();
  if (ghLogin) return ghLogin;
  const cfg = capture(["git", "config", "github.user"], timeoutMs);
  const cfgLogin = cfg?.split(/\r?\n/)[0]?.trim();
  if (cfgLogin) return cfgLogin;
  const url = capture(["git", "remote", "get-url", remote], timeoutMs);
  const owner = url?.split(/\r?\n/)[0]?.trim();
  return owner ? githubOwner(owner) : null;
}

async function resolveGithubToken(timeoutMs: number): Promise<string | null> {
  const env = process.env.GITHUB_TOKEN?.trim();
  if (env) return env;
  const out = capture(["gh", "auth", "token"], timeoutMs);
  const token = out?.split(/\r?\n/)[0]?.trim();
  return token || null;
}

const defaultFetchJson: FetchJson = async (url, token, timeoutMs) => {
  const headers: Record<string, string> = {
    Accept: "application/vnd.github+json",
    "User-Agent": "losos-hooks",
  };
  if (token) headers.Authorization = `Bearer ${token}`;
  const res = await fetch(url, { headers, signal: AbortSignal.timeout(timeoutMs) });
  if (!res.ok) throw new Error(`GitHub API ${res.status}`);
  return res.json();
};

export function normalizeSshKey(key: string): string {
  return key.trim().split(/\s+/).slice(0, 2).join(" ");
}

/** Whether any of the GitHub GPG key entries matches the fingerprint or its
 *  case-insensitive 16-character long key id (primary or a subkey). */
export function gpgKeyPresent(fingerprint: string, entries: unknown[]): boolean {
  const fp = fingerprint.replace(/\s+/g, "").toUpperCase();
  if (!fp) return false;
  const longId = fp.slice(-16);
  const matches = (value: unknown): boolean => {
    if (typeof value !== "string") return false;
    const v = value.replace(/\s+/g, "").toUpperCase();
    return v === fp || v === longId || v.includes(fp) || v.includes(longId);
  };
  return entries.some((entry) => {
    if (!entry || typeof entry !== "object") return false;
    const e = entry as Record<string, unknown>;
    if (matches(e.key_id) || matches(e.raw_key)) return true;
    if (!Array.isArray(e.subkeys)) return false;
    return e.subkeys.some((s) => s && typeof s === "object" && matches((s as Record<string, unknown>).key_id));
  });
}

export function sshMissingMessage(login: string, key: string): string {
  return [
    `WARNING: your SSH key (${key}) is not uploaded to GitHub user ${login} as a signing key.`,
    "CI will not be able to verify your hook proof until you add it as a Signing key at:",
    "  https://github.com/settings/ssh/new",
  ].join("\n");
}

export function gpgMissingMessage(login: string, fingerprint: string): string {
  return [
    `WARNING: your GPG key (${fingerprint}) is not uploaded to GitHub user ${login} as a signing key.`,
    "CI will not be able to verify your hook proof until you add it as a Signing key at:",
    "  https://github.com/settings/gpg/new",
  ].join("\n");
}

const oneLine = (reason: string): string => reason.replace(/\s+/g, " ").trim();

/** Check whether the local signing key is among the user's GitHub keys. */
export async function checkGithubSigningKey(
  signer: SignerRecord,
  deps: GithubDeps = {},
): Promise<GithubCheckResult> {
  if (signer.format === "unsigned" || !signer.key) return { status: "present" };
  const timeoutMs = deps.timeoutMs ?? 5000;
  let login = deps.username;
  if (login === undefined) {
    try {
      login = deps.resolveUsername
        ? await deps.resolveUsername()
        : await resolveGithubUsername(deps.remote ?? "origin", timeoutMs);
    } catch {
      login = null;
    }
  }
  if (!login) {
    return {
      status: "degraded",
      message: "GitHub signing-key check skipped: could not determine your GitHub username; continuing",
    };
  }
  let token = deps.token;
  if (token === undefined) {
    try {
      token = deps.resolveToken ? await deps.resolveToken() : await resolveGithubToken(timeoutMs);
    } catch {
      token = null;
    }
  }
  const url =
    signer.format === "ssh"
      ? `https://api.github.com/users/${encodeURIComponent(login)}/ssh_signing_keys`
      : `https://api.github.com/users/${encodeURIComponent(login)}/gpg_keys`;
  let data: unknown;
  try {
    data = await (deps.fetchJson ?? defaultFetchJson)(url, token ?? null, timeoutMs);
  } catch (e) {
    const reason = oneLine(e instanceof Error ? e.message : String(e));
    return {
      status: "degraded",
      message: `GitHub signing-key check skipped (offline, timed out or rate-limited): ${reason}`,
    };
  }
  if (!Array.isArray(data)) {
    const message =
      data && typeof data === "object" && typeof (data as Record<string, unknown>).message === "string"
        ? oneLine(String((data as Record<string, unknown>).message))
        : "unexpected response";
    return {
      status: "degraded",
      message: `GitHub signing-key check skipped (rate-limited or unexpected response): ${message}`,
    };
  }
  if (signer.format === "ssh") {
    const local = normalizeSshKey(signer.key);
    const found = data.some(
      (entry) =>
        entry !== null &&
        typeof entry === "object" &&
        typeof (entry as Record<string, unknown>).key === "string" &&
        normalizeSshKey(String((entry as Record<string, unknown>).key)) === local,
    );
    return found ? { status: "present" } : { status: "missing", message: sshMissingMessage(login, local) };
  }
  return gpgKeyPresent(signer.key, data)
    ? { status: "present" }
    : { status: "missing", message: gpgMissingMessage(login, signer.key) };
}
