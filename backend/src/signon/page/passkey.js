// LosOS Login's passkey buttons. Without this script (or without passkey
// support in the browser) the buttons stay hidden and the forms work as
// they are. Binary values travel as base64url, as the box expects them.
"use strict";

(() => {
  const paths = {
    first: "/auth/api/firstfactor/passkey",
    second: "/auth/api/secondfactor/webauthn",
  };

  const fromBase64 = (text) => {
    const plain = text.replace(/-/g, "+").replace(/_/g, "/");
    const padded = plain + "=".repeat((4 - (plain.length % 4)) % 4);
    return Uint8Array.from(atob(padded), (c) => c.charCodeAt(0));
  };

  const toBase64 = (buffer) => {
    let text = "";
    for (const byte of new Uint8Array(buffer)) text += String.fromCharCode(byte);
    return btoa(text).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, "");
  };

  const decodeOptions = (publicKey) => ({
    ...publicKey,
    challenge: fromBase64(publicKey.challenge),
    allowCredentials: (publicKey.allowCredentials || []).map((key) => ({ ...key, id: fromBase64(key.id) })),
  });

  const encodeAnswer = (credential) => {
    const answer = credential.response;
    return {
      id: credential.id,
      rawId: toBase64(credential.rawId),
      type: credential.type,
      response: {
        clientDataJSON: toBase64(answer.clientDataJSON),
        authenticatorData: toBase64(answer.authenticatorData),
        signature: toBase64(answer.signature),
        userHandle: answer.userHandle ? toBase64(answer.userHandle) : null,
      },
    };
  };

  const target = () => {
    const field = document.querySelector("[data-passkey-target]") || document.querySelector("input[name=rd]");
    return field && field.value ? field.value : undefined;
  };

  const remembered = () => {
    const box = document.querySelector("input[name=remember]");
    return box ? box.checked : false;
  };

  const say = (text) => {
    const notice = document.querySelector("[data-passkey-notice]");
    if (!notice) return;
    notice.textContent = text;
    notice.hidden = false;
  };

  const ask = async (path, init) => {
    const reply = await fetch(path, { credentials: "same-origin", ...init });
    const body = await reply.json();
    if (!reply.ok || body.status !== "OK") throw new Error("refused");
    return body.data || {};
  };

  const run = async (button) => {
    const path = paths[button.dataset.passkey];
    if (!path) return;
    button.disabled = true;
    try {
      const options = await ask(path, { headers: { accept: "application/json" } });
      const credential = await navigator.credentials.get({ publicKey: decodeOptions(options.publicKey) });
      if (!credential) throw new Error("cancelled");
      const done = await ask(path, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ response: encodeAnswer(credential), targetURL: target(), keepMeLoggedIn: remembered() }),
      });
      location.assign(done.redirect || "/");
    } catch {
      say("That passkey did not work. Try again, or use the form.");
    } finally {
      button.disabled = false;
    }
  };

  if (!window.PublicKeyCredential || !navigator.credentials) return;
  for (const button of document.querySelectorAll("[data-passkey]")) {
    button.hidden = false;
    button.addEventListener("click", () => void run(button));
  }
})();
