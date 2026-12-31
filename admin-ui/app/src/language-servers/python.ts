/* basedpyright, from its authors' build for browsers (the npm package
 * `browser-basedpyright`): a worker of its own that speaks the Language
 * Server Protocol, and asks for a second one to work in the background. */

import type { Hint } from "./protocol";
import { serve } from "./serve";
import type { Files } from "./untar";

interface Message {
  id?: number | string;
  method?: string;
  type?: string;
  params?: { items?: unknown[] };
  result?: unknown;
  error?: { message: string };
  initialData?: unknown;
  port?: MessagePort;
}

/** The protocol's number for a parameter's name; a type is 1. */
enum Kind {
  Parameter = 2,
}

interface Found {
  kind?: number;
  position: { line: number; character: number };
  label: string | { value: string }[];
}

class Pyright {
  readonly #address: string;
  readonly #worker: Worker;
  readonly #waiting = new Map<number, { done: (result: unknown) => void; failed: (why: Error) => void }>();
  #last = 0;

  constructor(server: Files) {
    const script = server.get("package/dist/pyright.worker.js");
    if (script === undefined) throw new Error("the package has no server");
    this.#address = URL.createObjectURL(new Blob([script as BlobPart], { type: "text/javascript" }));
    this.#worker = this.#start();
    this.#worker.onmessage = (event: MessageEvent<Message>) => this.#hear(event.data);
    this.#worker.postMessage({ type: "browser/boot", mode: "foreground" });
  }

  ask(method: string, params: object): Promise<unknown> {
    const id = ++this.#last;
    this.#send({ id, method, params });
    return new Promise((done, failed) => this.#waiting.set(id, { done, failed }));
  }

  tell(method: string, params: object): void {
    this.#send({ method, params });
  }

  #start(): Worker {
    const worker = new Worker(this.#address);
    worker.onerror = (error) => {
      for (const { failed } of this.#waiting.values()) failed(new Error(error.message));
    };
    return worker;
  }

  #send(message: object): void {
    this.#worker.postMessage({ jsonrpc: "2.0", ...message });
  }

  #hear(message: Message): void {
    const { id, method, port } = message;
    if (message.type === "browser/newWorker" && port !== undefined) {
      this.#start().postMessage({ type: "browser/boot", mode: "background", initialData: message.initialData, port }, [port]);
    } else if (id !== undefined && method !== undefined) {
      const wanted = { callArgumentNames: true, variableTypes: false, functionReturnTypes: false, genericTypes: false };
      const settings = message.params?.items?.map(() => ({ inlayHints: wanted, analysis: { inlayHints: wanted } }));
      this.#send({ id, result: method === "workspace/configuration" ? settings : null });
    } else if (id !== undefined) {
      const asked = this.#waiting.get(Number(id));
      this.#waiting.delete(Number(id));
      if (message.error === undefined) asked?.done(message.result);
      else asked?.failed(new Error(message.error.message));
    }
  }
}

serve(async (server, code) => {
  const pyright = new Pyright(server);
  const folder = { uri: "file:///code/", name: "code" };
  await pyright.ask("initialize", {
    processId: null,
    rootUri: folder.uri,
    workspaceFolders: [folder],
    capabilities: { workspace: { configuration: true, workspaceFolders: true }, textDocument: { inlayHint: {} } },
    initializationOptions: { files: Object.fromEntries([...code].map(([path, text]) => [`/code/${path}`, text])) },
  });
  pyright.tell("initialized", {});
  return async (path): Promise<Hint[]> => {
    const text = code.get(path);
    if (text === undefined) return [];
    const uri = `file:///code/${path.split("/").map(encodeURIComponent).join("/")}`;
    pyright.tell("textDocument/didOpen", { textDocument: { uri, languageId: "python", version: 1, text } });
    const range = { start: { line: 0, character: 0 }, end: { line: text.split("\n").length, character: 0 } };
    const found = await pyright.ask("textDocument/inlayHint", { textDocument: { uri }, range });
    pyright.tell("textDocument/didClose", { textDocument: { uri } });
    const names = ((found ?? []) as Found[]).filter(({ kind }) => kind === Kind.Parameter);
    return names.map(({ position, label }) => {
      const words = typeof label === "string" ? label : label.map(({ value }) => value).join("");
      return [position.line + 1, position.character, words];
    });
  };
});
