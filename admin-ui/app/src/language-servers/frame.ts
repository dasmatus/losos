/* The page a language server runs in, /language-servers/index.html, loaded
 * with `sandbox="allow-scripts"`: it has an origin of its own that nothing
 * else shares, so the server sees no sign-in and no storage, and its policy
 * (modules/mason.nix) leaves it no network. All it gets is what the page
 * hands over. */

import type { Start } from "./protocol";

window.addEventListener("message", (event: MessageEvent<Start>) => {
  const port = event.ports[0];
  if (event.source !== window.parent || port === undefined) return;
  const { code, server, sources } = event.data;
  const worker = new Worker(URL.createObjectURL(new Blob([code], { type: "text/javascript" })));
  worker.onmessage = (said) => port.postMessage(said.data);
  worker.onerror = (error) => port.postMessage({ broken: error.message });
  port.onmessage = (asked) => worker.postMessage(asked.data);
  worker.postMessage({ server, sources }, [server, sources]);
});
