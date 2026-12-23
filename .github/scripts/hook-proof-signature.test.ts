import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import * as path from "node:path";
import { type Proof, type ProofCheck, verifyProof } from "./hook-proof";

const sha = "a".repeat(40);
const tree = "b".repeat(40);
const base = "c".repeat(40);
const repo = "dasmatus/losos";
const login = "dev";

const tempDir = (prefix: string): string => mkdtempSync(path.join(tmpdir(), prefix));

function proof(signer: Proof["signer"]): Proof {
  const commit = "d".repeat(40);
  const commitTree = "e".repeat(40);
  return {
    version: 1,
    repo,
    sha,
    tree,
    base,
    prePush: { checks: [{ name: "commits", status: "passed" }] },
    preCommit: [{ commit, tree: commitTree, record: { tree: commitTree, passed: true } }],
    signer,
  };
}

function write(dir: string, value: Proof): void {
  writeFileSync(path.join(dir, "proof.json"), `${JSON.stringify(value, null, 2)}\n`);
}

const verify = (dir: string, fetchJson: (url: string) => Promise<unknown>) =>
  verifyProof({ dir, sha, tree, base, login, repo, fetchJson: async (url) => fetchJson(url) });

const signature = (checks: ProofCheck[]): ProofCheck => checks.find((check) => check.name === "signature")!;

function sshKey(dir: string): { privateKey: string; publicKey: string } {
  const privateKey = path.join(dir, "id_ed25519");
  const generated = spawnSync("ssh-keygen", ["-q", "-t", "ed25519", "-N", "", "-f", privateKey], { encoding: "utf8" });
  expect(generated.status).toBe(0);
  const publicKey = readFileSync(`${privateKey}.pub`, "utf8").trim().split(/\s+/).slice(0, 2).join(" ");
  return { privateKey, publicKey };
}

function signSsh(privateKey: string, dir: string): void {
  const proofPath = path.join(dir, "proof.json");
  const signed = spawnSync("ssh-keygen", ["-Y", "sign", "-n", "losos-hook-proof", "-f", privateKey, proofPath], {
    encoding: "utf8",
  });
  expect(signed.status).toBe(0);
  renameSync(`${proofPath}.sig`, path.join(dir, "proof.sig"));
}

test("a good SSH-signed proof verifies against the user's GitHub key", async () => {
  const dir = tempDir("losos-hook-proof-ssh.");
  try {
    const key = sshKey(dir);
    write(dir, proof({ format: "ssh", key: key.publicKey }));
    signSsh(key.privateKey, dir);
    const result = await verify(dir, async () => [{ key: key.publicKey }]);
    expect(signature(result.checks).ok).toBe(true);
    expect(result.ok).toBe(true);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("a tampered proof.json fails SSH verification", async () => {
  const dir = tempDir("losos-hook-proof-tamper.");
  try {
    const key = sshKey(dir);
    write(dir, proof({ format: "ssh", key: key.publicKey }));
    signSsh(key.privateKey, dir);
    const proofPath = path.join(dir, "proof.json");
    writeFileSync(proofPath, readFileSync(proofPath, "utf8").replace(/"repo": "[^"]+"/, '"repo": "evil/losos"'));
    const result = await verify(dir, async () => [{ key: key.publicKey }]);
    expect(signature(result.checks).ok).toBe(false);
    expect(result.ok).toBe(false);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

const gpgAvailable = spawnSync("gpg", ["--version"], { encoding: "utf8" }).status === 0;

function gpg(home: string, args: string[]): string {
  const result = spawnSync("gpg", ["--batch", "--homedir", home, ...args], {
    encoding: "utf8",
    env: { ...process.env, GNUPGHOME: home },
  });
  expect(result.status).toBe(0);
  return String(result.stdout ?? "");
}

test.skipIf(!gpgAvailable)("a good OpenPGP-signed proof verifies against the user's GitHub key", async () => {
  const home = tempDir("losos-hook-proof-gpg.");
  const dir = tempDir("losos-hook-proof-gpg-proof.");
  try {
    gpg(home, [
      "--pinentry-mode",
      "loopback",
      "--passphrase",
      "",
      "--quick-gen-key",
      "LosOS Test <test@example.com>",
      "ed25519",
      "sign",
      "never",
    ]);
    const fingerprint = gpg(home, ["--with-colons", "--list-keys"])
      .split("\n")
      .find((line) => line.startsWith("fpr:"))!
      .split(":")[9]!;
    write(dir, proof({ format: "openpgp", key: fingerprint }));
    gpg(home, [
      "--yes",
      "--detach-sign",
      "--armor",
      "-u",
      fingerprint,
      "-o",
      path.join(dir, "proof.sig"),
      path.join(dir, "proof.json"),
    ]);
    const publicKey = gpg(home, ["--armor", "--export", fingerprint]);
    const result = await verify(dir, async () => [{ raw_key: publicKey, subkeys: [] }]);
    expect(signature(result.checks).ok).toBe(true);
    expect(result.ok).toBe(true);
  } finally {
    rmSync(home, { recursive: true, force: true });
    rmSync(dir, { recursive: true, force: true });
  }
});
