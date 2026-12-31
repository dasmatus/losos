/* The chat keys with a real passkey: Chromium's virtual authenticator
 * (CDP WebAuthn, with PRF) behind src/chat/keys/. The passkey is the one
 * the person signs in with, added through LosOS Login. The first device
 * saves only a seal, another opens it with one prompt, an unlocked device
 * without its key gets a second one, and refusals are told apart. */

import type { CDPSession, Page } from "playwright";
import assert from "./assert.ts";
import { launch, runner } from "./harness.ts";
import { LoginPasskeys } from "./login-passkeys.ts";

const outdir = `${Bun.env.TMPDIR ?? "/tmp"}/chat-keys-${crypto.randomUUID()}`;
const built = await Bun.build({
  entrypoints: [`${import.meta.dir}/fixtures/chat-keys/entry.ts`],
  outdir,
  root: `${import.meta.dir}/..`,
  target: "browser",
  define: { "process.env.NODE_ENV": '"development"' },
});
if (!built.success) throw new Error(`bundling the chat keys harness failed:\n${built.logs.join("\n")}`);

// The box's side: seals per person, as backend/plugins/chatkeys keeps them.
let seals: unknown[] = [];
const login = new LoginPasskeys();
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(req) {
    const path = new URL(req.url).pathname;
    const signOn = path.startsWith("/auth/") ? login.answer({ path, method: req.method, body: req.method === "POST" ? await req.json() : null }) : null;
    if (signOn !== null) return Response.json(signOn.json, { status: signOn.status });
    if (path === "/api/chat/keys" && req.method === "PUT") {
      const body = (await req.json()) as { seal: { credentialId: string }; fresh: boolean };
      seals = body.fresh ? [body.seal] : [...seals.filter((s) => (s as { credentialId: string }).credentialId !== body.seal.credentialId), body.seal];
      return Response.json({ seals });
    }
    if (path === "/api/chat/keys") return Response.json({ seals });
    if (path === "/entry.js") return new Response(Bun.file(`${outdir}/tests/fixtures/chat-keys/entry.js`), { headers: { "Content-Type": "text/javascript" } });
    return new Response('<!doctype html><script type="module" src="/entry.js"></script>', { headers: { "Content-Type": "text/html" } });
  },
});

const { check, finish } = runner();
const browser = await launch();
const context = await browser.newContext();

/** A page on localhost (a WebAuthn host; an IP address is not) with its
 *  own virtual authenticator. */
async function device(hasPrf: boolean): Promise<{ page: Page; cdp: CDPSession }> {
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  await cdp.send("WebAuthn.enable");
  await cdp.send("WebAuthn.addVirtualAuthenticator", {
    options: { protocol: "ctap2", transport: "internal", hasResidentKey: true, hasUserVerification: true, isUserVerified: true, hasPrf, automaticPresenceSimulation: true },
  });
  await page.goto(`http://localhost:${server.port}/`);
  await page.waitForFunction(() => "flow" in window);
  return { page, cdp };
}

/** The harness's globals (fixtures/chat-keys/entry.ts). */
type World = Record<string, any>;

try {
  const first = await device(true);

  await check("a person with no passkey in LosOS Login is not asked for one", async () => {
    const why = await first.page.evaluate(async () => {
      const w = window as never as World;
      return w.flow(new w.StandIn(w.account)).setUp(w.use).then(() => "set up", (e: { why?: string }) => e.why ?? String(e));
    });
    assert.equal(why, "noPrf");
    assert.equal(seals.length, 0);
  });

  await check("adding one waits for the password, then the first device sets up with it", async () => {
    login.elevated = false;
    const refused = await first.page.evaluate(async () => {
      const w = window as never as World;
      return w.flow(new w.StandIn(w.account)).setUp(w.ChatPasskey.add).then(() => "set up", (e: { reason?: string }) => e.reason ?? String(e));
    });
    assert.equal(refused, "elevation");
    login.elevated = true;
    const calls = await first.page.evaluate(async () => {
      const w = window as never as World;
      const client = new w.StandIn(w.account);
      await w.flow(client).setUp(w.ChatPasskey.add);
      return client.calls;
    });
    assert.deepEqual(calls, ["crossSigning", "secretStorage"]);
    assert.equal(login.ids.length, 1, "LosOS Login has not got the passkey");
    assert.equal(seals.length, 1);
    const seal = seals[0] as { rpId: string; credentialId: string };
    assert.equal(seal.rpId, "localhost");
    assert.equal(seal.credentialId, login.ids[0]);
  });

  await check("another device opens the seal with that passkey", async () => {
    // The same authenticator stands for a synced passkey: a copied virtual
    // credential loses its PRF secret.
    const out = await first.page.evaluate(async () => {
      const w = window as never as World;
      const client = new w.StandIn(w.account);
      const keys = w.flow(client);
      return { done: await keys.unlock(), unsealed: await keys.unsealed(), calls: client.calls, secrets: await client.secrets() };
    });
    assert.equal(out.done, true);
    assert.deepEqual(out.unsealed, []);
    assert.deepEqual(out.calls, ["crossSigning", "backupKey", "restore"]);
    assert.equal(out.secrets[0], "the m.cross_signing.master");
  });

  await check("an unlock asked for during the first set-up waits for it", async () => {
    const out = await first.page.evaluate(async () => {
      const w = window as never as World;
      const client = new w.StandIn(w.account);
      const keys = w.flow(client);
      const made = keys.setUp(w.use);
      const unlocked = await keys.unlock().then(String, (e: Error) => e.message);
      await made;
      return { unlocked, calls: client.calls };
    });
    assert.equal(out.unlocked, "true");
    assert.deepEqual(out.calls, ["crossSigning", "secretStorage"]);
  });

  await check("an unlocked device without its key adds one, and the old key still works", async () => {
    const out = await first.page.evaluate(async () => {
      const w = window as never as World;
      const old = new w.StandIn(w.account);
      await w.flow(old).unlock();
      const oldSeal = (await (await fetch("/api/chat/keys")).json()).seals[0];
      await w.flow(new w.StandIn(w.account)).adopt(w.use);
      const newSeal = (await (await fetch("/api/chat/keys")).json()).seals[0];
      const next = new w.StandIn(w.account);
      const done = await w.flow(next).unlock();
      const usual = await next.secretStorage.getDefaultKeyId();
      return { changed: oldSeal.ciphertext !== newSeal.ciphertext, done, viaUsual: (await next.keys.get([usual])) !== null, next: await next.secrets(), old: await old.secrets() };
    });
    assert.equal(out.changed, true);
    assert.equal(out.done, true);
    assert.equal(out.viaUsual, false, "the new key is not a second one");
    assert.ok(!out.next.includes(null), `the new key misses a secret: ${out.next}`);
    assert.deepEqual(out.old, out.next, "the old key lost a secret");
  });

  await check("a seal for another account's key is refused, not used", async () => {
    const reason = await first.page.evaluate(async () => {
      const w = window as never as World;
      const kept = (await (await fetch("/api/chat/keys")).json()).seals[0];
      const other = new w.Account();
      await w.flow(new w.StandIn(other)).setUp(w.use);
      await fetch("/api/chat/keys", { method: "PUT", body: JSON.stringify({ seal: kept, fresh: true }) });
      return w.flow(new w.StandIn(other)).unlock().then(() => "opened", (e: Error) => e.message);
    });
    assert.equal(reason, "the sealed key is not this account's");
    await first.page.close();
  });

  await check("a device without the passkey is refused, not left waiting", async () => {
    const page = (await device(true)).page;
    const started = Date.now();
    const why = await page.evaluate(async () => {
      const w = window as never as World;
      return w.flow(new w.StandIn(w.account)).unlock().then(() => "opened", (e: { why?: string }) => e.why ?? String(e));
    });
    assert.equal(why, "needsGesture");
    assert.ok(Date.now() - started < 60_000, "the prompt waited for its timeout");
    await page.close();
  });

  await check("a passkey without PRF is told apart from a refusal", async () => {
    const page = (await device(false)).page;
    const why = await page.evaluate(async () => {
      const w = window as never as World;
      return w.flow(new w.StandIn(w.account)).setUp(w.ChatPasskey.add).then(() => "set up", (e: { why?: string }) => e.why ?? String(e));
    });
    assert.equal(why, "noPrf");
    await page.close();
  });
} finally {
  await browser.close();
  server.stop(true);
}
finish();
