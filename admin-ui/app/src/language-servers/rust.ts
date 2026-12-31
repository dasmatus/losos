/* rust-analyzer, built for the browser by nix/rust-analyzer-web, which says
 * what the package holds: the server, and the source of Rust's library. */

import type { Hint } from "./protocol";
import { run, serve } from "./serve";
import { texts } from "./untar";

interface Repository {
  put(path: string, text: string): void;
  open(): void;
  hints(path: string): string;
}

interface Analyzer {
  initSync(given: { module: Uint8Array }): void;
  Repository: new () => Repository;
}

/** What the package's script leaves behind. */
declare const wasm_bindgen: Analyzer;

serve((server, code) => {
  run(server.get("package/server.js"));
  const module = server.get("package/server_bg.wasm");
  if (module === undefined) throw new Error("the package has no server");
  wasm_bindgen.initSync({ module });
  const repository = new wasm_bindgen.Repository();
  for (const [path, text] of texts(server)) {
    if (path.startsWith("package/std/")) repository.put(path.slice("package".length), text);
  }
  for (const [path, text] of code) repository.put(path, text);
  repository.open();
  return (path) => JSON.parse(repository.hints(path)) as Hint[];
});
