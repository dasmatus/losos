// The passkey a person signs in with, for nix/tests/chat-browser.ts: added
// to their sign-in from Chat or from Settings, it opens their messages on
// every device it reaches. The labels are src/i18n/chat.ts's.

/** A page with a passkey authenticator that has PRF, as a phone or a
 *  password manager offers. */
export async function passkeys(context) {
  const page = await context.newPage();
  const cdp = await context.newCDPSession(page);
  await cdp.send("WebAuthn.enable");
  const options = { protocol: "ctap2", transport: "internal", hasResidentKey: true, hasUserVerification: true, isUserVerified: true };
  await cdp.send("WebAuthn.addVirtualAuthenticator", { options: { ...options, hasPrf: true, automaticPresenceSimulation: true } });
  return page;
}

/** Adds a passkey under Settings > Account, typing the password again. */
export async function addInSettings(page, password: string) {
  await page.goto(new URL("/settings/account", page.url()).href);
  await page.getByTestId("own-factors-passkey-label").fill("Laptop");
  await page.getByTestId("own-factors-passkey-add").click();
  await confirmPassword(page, password);
  await page.getByTestId("own-factors-passkey").getByText("Laptop").waitFor();
}

async function confirmPassword(page, password: string) {
  await page.getByTestId("own-factors-password").fill(password);
  await page.keyboard.press("Enter");
}

/** The first device of a person who signs in with only a password: Message
 *  keys adds a passkey to their sign-in, and only on their click. */
export async function addInChat(page, password: string, shot: (name: string) => Promise<void>) {
  const factors = async () => (await (await page.request.get(new URL("/auth/api/user/factors", page.url()).href)).json()).data.passkeys.length;
  await page.locator('[data-trust="new"]').waitFor();
  await page.waitForTimeout(5000);
  await shot("keys-list");
  await page.locator('[data-trust="new"]').click();
  await page.locator('[data-chat-keys="add"]').waitFor();
  if ((await factors()) !== 0) throw new Error("Chat added a passkey without a click");
  await shot("keys-dialog");
  await page.getByRole("button", { name: "Add a passkey" }).click();
  await confirmPassword(page, password);
  await page.locator('[data-trust="ready"]').waitFor();
  await page.getByRole("dialog", { name: "Message keys" }).waitFor({ state: "hidden" });
  if ((await factors()) !== 1) throw new Error("LosOS Login has not got the passkey");
}

/** Another device of the person whose passkey `owner`'s page holds, as a
 *  synced passkey is there too: each prompt is answered by that page, since
 *  a copied virtual credential loses its PRF secret. The first prompt Chat
 *  opens by itself is refused, as Safari does without a click. */
export async function syncPasskey(context, owner, refuse: boolean) {
  await context.exposeFunction("ownersPasskey", (asked) => owner.evaluate(answerFor, asked));
  await context.addInitScript(askTheOwner, refuse);
}

/** In the new device's page: sends each prompt over as plain numbers. */
function askTheOwner(refuse: boolean) {
  const plain = (bytes) => [...new Uint8Array(bytes.buffer ?? bytes, bytes.byteOffset ?? 0, bytes.byteLength)];
  let refused = !refuse;
  navigator.credentials.get = async ({ publicKey }) => {
    const salts = publicKey.extensions?.prf?.evalByCredential;
    if (salts !== undefined && !refused) {
      refused = true;
      throw new DOMException("no click", "NotAllowedError");
    }
    const found = await (window as any).ownersPasskey({
      challenge: plain(publicKey.challenge),
      rpId: publicKey.rpId,
      allowed: (publicKey.allowCredentials ?? []).map((key) => plain(key.id)),
      salts: Object.entries(salts ?? {}).map(([id, value]) => [id, plain((value as any).first)]),
    });
    const bytes = (list) => (list === null ? null : new Uint8Array(list).buffer);
    const response = Object.fromEntries(Object.entries(found.response).map(([key, list]) => [key, bytes(list)]));
    const prf = found.prf === null ? {} : { prf: { results: { first: bytes(found.prf) } } };
    const fields = { id: found.id, rawId: bytes(found.rawId), type: "public-key", response, getClientExtensionResults: () => prf };
    return Object.create(PublicKeyCredential.prototype, Object.fromEntries(Object.entries(fields).map(([key, value]) => [key, { value }])));
  };
}

/** In the owner's page: the real prompt, answered by its authenticator. */
async function answerFor({ challenge, rpId, allowed, salts }) {
  const bytes = (list) => new Uint8Array(list);
  const prf = salts.length === 0 ? {} : { prf: { evalByCredential: Object.fromEntries(salts.map(([id, salt]) => [id, { first: bytes(salt) }])) } };
  const allowCredentials = allowed.map((id) => ({ type: "public-key", id: bytes(id) }));
  const got: any = await navigator.credentials.get({ publicKey: { challenge: bytes(challenge), rpId, allowCredentials, userVerification: "required", extensions: prf } as any });
  const plain = (buffer) => (buffer ? [...new Uint8Array(buffer)] : null);
  const { clientDataJSON, authenticatorData, signature, userHandle } = got.response;
  return {
    id: got.id,
    rawId: plain(got.rawId),
    response: { clientDataJSON: plain(clientDataJSON), authenticatorData: plain(authenticatorData), signature: plain(signature), userHandle: plain(userHandle) },
    prf: plain(got.getClientExtensionResults().prf?.results?.first),
  };
}

/** Signs in on LosOS Login's page with the passkey alone. */
export async function signInWithPasskey(page, origin: string) {
  await page.goto(`${origin}/auth/`);
  await page.locator('[data-passkey="first"]').click();
  await page.waitForURL((url) => !url.pathname.startsWith("/auth/"));
}

/** A device whose browser wanted a click: a message it cannot read leads to
 *  Message keys, where the same passkey opens everything. */
export async function unlockOnClick(page, shot: (name: string) => Promise<void>) {
  await page.getByRole("log").getByRole("button", { name: "Message keys" }).first().click();
  await page.locator('[data-chat-keys="use"]').waitFor();
  if ((await page.getByRole("dialog").getByRole("textbox").count()) !== 0) throw new Error("there is still a key to type");
  await shot("second-device-dialog");
  await page.getByRole("button", { name: "Use your passkey" }).click();
  await page.locator('[data-trust="ready"]').waitFor();
}
