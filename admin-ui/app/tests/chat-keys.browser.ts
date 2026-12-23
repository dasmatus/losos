/* The chat keys with a real passkey: Chromium's virtual authenticator
 * (CDP WebAuthn, with PRF) behind src/chat/keys/. The first device sets
 * up and saves only a seal; a fresh client opens it with one passkey
 * prompt and unlocks; a seal of another key is refused; a device without
 * the passkey is refused at once; an authenticator without PRF is told
 * apart from a refusal. */

import type { CDPSession, Page } from "playwright";
import assert from "./assert.ts";
import { launch, runner } from "./harness.ts";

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
const server = Bun.serve({
  hostname: "127.0.0.1",
  port: 0,
  async fetch(req) {
    const path = new URL(req.url).pathname;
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

try {
  const first = await device(true);
  await check("the first device seals its key and the box gets only the seal", async () => {
    const out = await first.page.evaluate(async () => {
      const w = window as never as Record<string, any>;
      const client = new w.StandIn();
      await w.flow(client).setUp();
      return { calls: client.calls, key: Array.from(client.key as Uint8Array) };
    });
    assert.deepEqual(out.calls, ["crossSigning", "secretStorage"]);
    assert.equal(seals.length, 1);
    const text = JSON.stringify(seals[0]);
    assert.ok(text.includes('"rpId":"localhost"'), text);
    const plain = btoa(String.fromCharCode(...out.key)).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
    assert.ok(!text.includes(plain), "the seal carries the key in the clear");
    // The second device: a fresh client and an empty key cache, with the
    // same passkey (a synced one; a copied virtual credential loses its
    // PRF secret, so the authenticator stays the same).
    const unlocked = await first.page.evaluate(async (key) => {
      const w = window as never as Record<string, any>;
      const client = new w.StandIn();
      client.key = Uint8Array.from(key);
      const done = await w.flow(client).unlock();
      return { done, calls: client.calls };
    }, out.key);
    assert.equal(unlocked.done, true);
    assert.deepEqual(unlocked.calls, ["crossSigning", "backupKey", "restore"]);
  });

  await check("an unlock or the recovery key asked for during the first set-up waits for it", async () => {
    const out = await first.page.evaluate(async () => {
      const w = window as never as Record<string, any>;
      const client = new w.StandIn();
      const keys = w.flow(client);
      const made = keys.setUp();
      const held = keys.held();
      const unlocked = await keys.unlock().then(String, (e: Error) => e.message);
      await made;
      return { unlocked, held: (await held) !== null, calls: client.calls };
    });
    assert.equal(out.unlocked, "true");
    assert.equal(out.held, true);
    assert.deepEqual(out.calls, ["crossSigning", "secretStorage"]);
  });

  await check("a seal for another account's key is refused, not used", async () => {
    const reason = await first.page.evaluate(async () => {
      const w = window as never as Record<string, any>;
      const client = new w.StandIn();
      client.key = new Uint8Array(32);
      return w.flow(client).unlock().then(() => "opened", (e: Error) => e.message);
    });
    assert.equal(reason, "the sealed key is not this account's");
    await first.page.close();
  });

  await check("a device without the passkey is refused, not left waiting", async () => {
    const page = (await device(true)).page;
    const started = Date.now();
    const why = await page.evaluate(async () => {
      const w = window as never as Record<string, any>;
      const client = new w.StandIn();
      client.key = new Uint8Array(32);
      return w.flow(client).unlock().then(() => "opened", (e: { why?: string }) => e.why ?? String(e));
    });
    assert.equal(why, "needsGesture");
    assert.ok(Date.now() - started < 60_000, "the prompt waited for its timeout");
    await page.close();
  });

  await check("an authenticator without PRF is told apart from a refusal", async () => {
    const page = (await device(false)).page;
    const why = await page.evaluate(async () => {
      const w = window as never as Record<string, any>;
      const client = new w.StandIn();
      return w.flow(client).setUp().then(() => "set up", (e: { why?: string }) => e.why ?? String(e));
    });
    assert.equal(why, "noPrf");
    await page.close();
  });
} finally {
  await browser.close();
  server.stop(true);
}
finish();
