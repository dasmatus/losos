import type { Hint, Said, Start } from "@/language-servers/protocol";
import { HintsFailure } from "./failure";
import type { Language } from "./language";
import { serverPackage } from "./package";

/* One language server at work on one commit, in a frame of its own
 * (src/language-servers/frame.ts). */

/** The commit whose code it reads. */
export interface Commit {
  owner: string;
  repo: string;
  sha: string;
}

async function sources({ owner, repo, sha }: Commit, language: Language): Promise<ArrayBuffer> {
  const path = [owner, repo, "sources", sha, language].map(encodeURIComponent).join("/");
  const answer = await fetch(`/repos/api/v1/repos/${path}`);
  if (answer.status === 413) throw new HintsFailure("gitHints.tooLarge");
  if (!answer.ok) throw new HintsFailure("gitHints.noCode");
  return answer.arrayBuffer();
}

async function workerCode(language: Language): Promise<string> {
  const answer = await fetch(`/language-servers/${language}.js`);
  if (!answer.ok) throw new HintsFailure("gitHints.stopped");
  return answer.text();
}

/** A new frame, once its script listens. */
function newFrame(): Promise<HTMLIFrameElement> {
  const frame = document.createElement("iframe");
  frame.setAttribute("sandbox", "allow-scripts");
  frame.hidden = true;
  frame.title = "";
  frame.src = "/language-servers/index.html";
  return new Promise((done) => {
    frame.onload = () => done(frame);
    document.body.append(frame);
  });
}

interface Waiting {
  done: (hints: readonly Hint[]) => void;
  failed: (why: Error) => void;
}

export class LanguageServer {
  readonly #frame: HTMLIFrameElement;
  readonly #port: MessagePort;
  readonly #waiting = new Map<number, Waiting>();
  #ready: () => void = () => undefined;
  #broken: Error | null = null;
  #last = 0;

  private constructor(frame: HTMLIFrameElement, port: MessagePort) {
    this.#frame = frame;
    this.#port = port;
  }

  static async start(commit: Commit, language: Language): Promise<LanguageServer> {
    const [server, code, script] = await Promise.all([serverPackage(language), sources(commit, language), workerCode(language)]);
    const frame = await newFrame();
    const { port1, port2 } = new MessageChannel();
    const started = new LanguageServer(frame, port1);
    const ready = started.#listen();
    const start: Start = { code: script, server, sources: code };
    // The frame's origin is opaque, so there is none to name.
    frame.contentWindow?.postMessage(start, "*", [port2, server, code]);
    await ready;
    return started;
  }

  #listen(): Promise<void> {
    return new Promise((done, failed) => {
      this.#ready = done;
      this.#waiting.set(0, { done: () => undefined, failed });
      this.#port.onmessage = (event: MessageEvent<Said>) => this.#hear(event.data);
    });
  }

  #hear(said: Said): void {
    if ("ready" in said) {
      this.#waiting.delete(0);
      this.#ready();
    } else if ("broken" in said) {
      console.error(`language server: ${said.broken}`);
      this.close();
    } else {
      this.#waiting.get(said.id)?.done(said.hints);
      this.#waiting.delete(said.id);
    }
  }

  /** The names in one file of the commit. */
  hints(path: string): Promise<readonly Hint[]> {
    if (this.#broken !== null) return Promise.reject(this.#broken);
    const id = ++this.#last;
    this.#port.postMessage({ id, path });
    return new Promise((done, failed) => this.#waiting.set(id, { done, failed }));
  }

  /** Ends it and gives its memory back. */
  close(): void {
    this.#broken = new HintsFailure("gitHints.stopped");
    this.#port.close();
    this.#frame.remove();
    for (const { failed } of this.#waiting.values()) failed(this.#broken);
    this.#waiting.clear();
  }
}
