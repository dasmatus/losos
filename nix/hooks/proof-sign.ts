// Signing a hook proof the way git signs commits: SSH keys through
// ssh-keygen, OpenPGP through gpg, or an explicit unsigned proof for the
// LOSOS_HOOKS_PROOF_UNSIGNED escape hatch.

import { existsSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import * as path from "node:path";

export type SshKeySource =
  | { kind: "literal"; literal: string; agent: true }
  | { kind: "file"; file: string; agent: boolean };
export type SignerRecord = { format: "ssh" | "openpgp" | "unsigned"; key: string | null; committer: string };
export type ResolvedSigner =
  | { kind: "ssh"; key: string; committer: string; program: string; source: SshKeySource }
  | { kind: "openpgp"; key: string; committer: string; program: string; user: string }
  | { kind: "unsigned"; key: null; committer: string };

type RunOpts = { cwd?: string; input?: string; timeout?: number };
type Capture = { status: number | null; stdout: string; stderr: string };
type Runner = (argv: string[], opts?: RunOpts) => Capture;
export type SignerOptions = { cwd?: string; home?: string; config?: (key: string) => string; run?: Runner };
function gitConfig(key: string, cwd?: string): string {
  const p = spawnSync("git", ["config", "--get", key], { cwd, encoding: "utf8" });
  return p.status === 0 ? String(p.stdout ?? "").trim() : "";
}

function defaultRun(argv: string[], opts: RunOpts = {}): Capture {
  const p = spawnSync(argv[0], argv.slice(1), {
    cwd: opts.cwd,
    input: opts.input,
    timeout: opts.timeout,
    encoding: "utf8",
    stdio: [opts.input !== undefined ? "pipe" : "ignore", "pipe", "pipe"],
  });
  return { status: p.status, stdout: String(p.stdout ?? ""), stderr: String(p.stderr ?? "") };
}

const configOf = (o?: SignerOptions): ((key: string) => string) =>
  o?.config ?? ((key: string) => gitConfig(key, o?.cwd));
const runOf = (o?: SignerOptions): Runner => o?.run ?? defaultRun;

function expandHome(file: string, home: string): string {
  if (file === "~") return home;
  return file.startsWith("~/") ? path.join(home, file.slice(2)) : file;
}

/** Parse `user.signingkey` for SSH: a private key path, a `.pub` path
 *  (agent), a `key::` literal, or an `ssh-` literal. */
export function parseSshSigningKey(value: string, home: string = process.env.HOME ?? ""): SshKeySource | null {
  const v = value.trim();
  if (!v) return null;
  if (v.startsWith("key::")) {
    const literal = v.slice("key::".length).trim();
    return literal ? { kind: "literal", literal, agent: true } : null;
  }
  if (v.startsWith("ssh-")) return { kind: "literal", literal: v, agent: true };
  const file = expandHome(v, home);
  return { kind: "file", file, agent: file.endsWith(".pub") };
}

function normalisePublicKey(text: string): string | null {
  const line = text.split(/\r?\n/).find((l) => l.trim().length > 0) ?? "";
  const parts = line.trim().split(/\s+/);
  return parts.length >= 2 ? `${parts[0]} ${parts[1]}` : null;
}

function publicKeyOf(source: SshKeySource, program: string, o?: SignerOptions): string | null {
  if (source.kind === "literal") return normalisePublicKey(source.literal);
  if (source.agent) {
    try {
      return normalisePublicKey(readFileSync(source.file, "utf8"));
    } catch {
      return null;
    }
  }
  const out = runOf(o)([program, "-y", "-f", source.file], { cwd: o?.cwd });
  return out.status === 0 ? normalisePublicKey(out.stdout) : null;
}

function defaultKeyFromCommand(command: string, o?: SignerOptions): string | null {
  const out = runOf(o)(["sh", "-c", command], { cwd: o?.cwd, timeout: 5000 });
  if (out.status !== 0) return null;
  const first = out.stdout.split(/\r?\n/)[0]?.trim() ?? "";
  return first || null;
}

function gpgFingerprint(program: string, user: string, o?: SignerOptions): string | null {
  const out = runOf(o)([program, "--batch", "--with-colons", "--fingerprint", user], { cwd: o?.cwd });
  if (out.status !== 0) return null;
  for (const line of out.stdout.split(/\r?\n/)) {
    const fields = line.split(":");
    if (fields[0] === "fpr" && fields[9]?.trim()) return fields[9].trim();
  }
  return null;
}

/** Resolve the signing key git is configured to use, or null when none
 *  (or x509, which is not supported) is configured. */
export function resolveSigner(o?: SignerOptions): ResolvedSigner | null {
  const config = configOf(o);
  const committer = config("user.email");
  const format = (config("gpg.format") || "openpgp").toLowerCase();
  if (format === "x509") return null;
  if (format === "ssh") {
    const program = config("gpg.ssh.program") || "ssh-keygen";
    let raw = config("user.signingkey");
    if (!raw) {
      const command = config("gpg.ssh.defaultKeyCommand");
      if (command) raw = defaultKeyFromCommand(command, o) ?? "";
    }
    const source = parseSshSigningKey(raw, o?.home ?? process.env.HOME ?? "");
    if (!source) return null;
    const key = publicKeyOf(source, program, o);
    if (!key) return null;
    return { kind: "ssh", key, committer, program, source };
  }
  if (format === "openpgp") {
    const program = config("gpg.openpgp.program") || config("gpg.program") || "gpg";
    const user = config("user.signingkey") || committer;
    if (!user) return null;
    const key = gpgFingerprint(program, user, o);
    if (!key) return null;
    return { kind: "openpgp", key, committer, program, user };
  }
  return null;
}

/** A signer for the LOSOS_HOOKS_PROOF_UNSIGNED opt-out. */
export function resolveUnsignedSigner(o?: SignerOptions): ResolvedSigner {
  return { kind: "unsigned", key: null, committer: configOf(o)("user.email") };
}

/** The signer object embedded in proof.json. */
export function signerRecord(signer: ResolvedSigner): SignerRecord {
  return { format: signer.kind, key: signer.kind === "unsigned" ? null : signer.key, committer: signer.committer };
}

type SshSigner = Extract<ResolvedSigner, { kind: "ssh" }>;
type GpgSigner = Extract<ResolvedSigner, { kind: "openpgp" }>;

function signSsh(proofPath: string, proofSig: string, signer: SshSigner, o?: SignerOptions): void {
  let tempDir: string | null = null;
  try {
    let keyfile: string;
    if (signer.source.kind === "literal") {
      tempDir = mkdtempSync(path.join(tmpdir(), "losos-proof-key."));
      keyfile = path.join(tempDir, "key.pub");
      writeFileSync(keyfile, `${signer.source.literal}\n`);
    } else keyfile = signer.source.file;
    const args = [
      signer.program, "-Y", "sign", "-n", "losos-hook-proof", "-f", keyfile,
      ...(signer.source.agent ? ["-U"] : []), proofPath,
    ];
    const out = runOf(o)(args, { cwd: o?.cwd });
    if (out.status !== 0) throw new Error(`ssh-keygen signing failed: ${out.stderr.trim()}`);
    const generated = `${proofPath}.sig`;
    if (!existsSync(generated)) throw new Error("ssh-keygen did not produce proof.json.sig");
    renameSync(generated, proofSig);
  } finally {
    if (tempDir) rmSync(tempDir, { recursive: true, force: true });
  }
}

function signOpenpgp(proofPath: string, proofSig: string, signer: GpgSigner, o?: SignerOptions): void {
  const args = [
    signer.program, "--batch", "--yes", "--detach-sign", "--armor",
    "--local-user", signer.user, "-o", proofSig, proofPath,
  ];
  const out = runOf(o)(args, { cwd: o?.cwd });
  if (out.status !== 0) throw new Error(`gpg signing failed: ${out.stderr.trim()}`);
  if (!existsSync(proofSig)) throw new Error("gpg did not produce proof.sig");
}

/** Sign `<dir>/proof.json` into `<dir>/proof.sig` (no-op for unsigned). */
export function signProof(dir: string, signer: ResolvedSigner, o?: SignerOptions): void {
  const proofPath = path.join(dir, "proof.json");
  const proofSig = path.join(dir, "proof.sig");
  if (!existsSync(proofPath)) throw new Error(`${proofPath} does not exist`);
  rmSync(proofSig, { force: true });
  if (signer.kind === "unsigned") return;
  if (signer.kind === "ssh") signSsh(proofPath, proofSig, signer, o);
  else signOpenpgp(proofPath, proofSig, signer, o);
}

/** The actionable early-failure message when no signing key is set up. */
export function noSigningKeyMessage(): string {
  return [
    "pre-push: no signing key is configured for hook proofs, so the proof cannot be signed.",
    "Set up SSH signing (recommended):",
    "  git config --global gpg.format ssh",
    "  git config --global user.signingkey ~/.ssh/id_ed25519.pub",
    "  add it as a Signing key at https://github.com/settings/ssh/new",
    "Or sign with GPG: git config --global user.signingkey <KEYID>",
    "  and add the key as a Signing key at https://github.com/settings/gpg/new",
    "To upload an unsigned proof anyway (CI will flag it):",
    "  LOSOS_HOOKS_PROOF_UNSIGNED=1 git push",
  ].join("\n");
}
