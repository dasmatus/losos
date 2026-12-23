import { expect, test } from "bun:test";
import { checkGithubSigningKey } from "./proof-github.ts";
import type { SignerRecord } from "./proof-sign.ts";

const sshSigner: SignerRecord = {
  format: "ssh",
  key: "ssh-ed25519 AAAA local",
  committer: "dev@example.com",
};

const gpgSigner: SignerRecord = {
  format: "openpgp",
  key: "1234567890ABCDEF1234567890ABCDEF12345678",
  committer: "dev@example.com",
};

test("GitHub SSH signing key present", async () => {
  const urls: string[] = [];
  const result = await checkGithubSigningKey(sshSigner, {
    username: "dev",
    token: null,
    fetchJson: async (url) => {
      urls.push(url);
      return [{ key: "ssh-ed25519 AAAA github-user" }];
    },
  });
  expect(result).toEqual({ status: "present" });
  expect(urls).toEqual(["https://api.github.com/users/dev/ssh_signing_keys"]);
});

test("GitHub SSH signing key missing returns an actionable message", async () => {
  const result = await checkGithubSigningKey(sshSigner, {
    username: "dev",
    token: null,
    fetchJson: async () => [{ key: "ssh-ed25519 BBBB someone-else" }],
  });
  expect(result.status).toBe("missing");
  if (result.status === "missing") {
    expect(result.message).toContain("CI will not be able to verify your hook proof");
    expect(result.message).toContain("Signing key");
    expect(result.message).toContain("https://github.com/settings/ssh/new");
  }
});

test("GitHub GPG signing key present via primary key or subkey", async () => {
  const primary = [{ key_id: gpgSigner.key, raw_key: null, subkeys: [] }];
  const subkey = [
    {
      key_id: "9999999999999999",
      raw_key: null,
      subkeys: [{ key_id: gpgSigner.key!.slice(-16) }],
    },
  ];
  for (const keys of [primary, subkey]) {
    let seen = "";
    const result = await checkGithubSigningKey(gpgSigner, {
      username: "dev",
      token: null,
      fetchJson: async (url) => {
        seen = url;
        return keys;
      },
    });
    expect(result).toEqual({ status: "present" });
    expect(seen).toBe("https://api.github.com/users/dev/gpg_keys");
  }
});

test("GitHub GPG signing key missing returns an actionable message", async () => {
  const result = await checkGithubSigningKey(gpgSigner, {
    username: "dev",
    token: null,
    fetchJson: async () => [
      { key_id: "FFFFFFFFFFFFFFFF", raw_key: null, subkeys: [{ key_id: "EEEEEEEEEEEEEEEE" }] },
    ],
  });
  expect(result.status).toBe("missing");
  if (result.status === "missing") {
    expect(result.message).toContain("CI will not be able to verify your hook proof");
    expect(result.message).toContain("Signing key");
    expect(result.message).toContain("https://github.com/settings/gpg/new");
  }
});

test("offline, network error and missing username degrade gracefully", async () => {
  const offline = await checkGithubSigningKey(sshSigner, {
    username: "dev",
    token: null,
    fetchJson: async () => {
      throw new Error("getaddrinfo ENOTFOUND api.github.com");
    },
  });
  expect(offline.status).toBe("degraded");
  if (offline.status === "degraded") {
    expect(offline.message).not.toContain("\n");
    expect(offline.message).toContain("GitHub signing-key check skipped");
  }
  const rateLimited = await checkGithubSigningKey(sshSigner, {
    username: "dev",
    token: null,
    fetchJson: async () => ({ message: "API rate limit exceeded\nplease retry" }),
  });
  expect(rateLimited.status).toBe("degraded");
  if (rateLimited.status === "degraded") expect(rateLimited.message).not.toContain("\n");
  const noUser = await checkGithubSigningKey(sshSigner, {
    username: null,
    token: null,
    fetchJson: async () => {
      throw new Error("the network must not be called");
    },
  });
  expect(noUser.status).toBe("degraded");
  if (noUser.status === "degraded") expect(noUser.message).not.toContain("\n");
});
