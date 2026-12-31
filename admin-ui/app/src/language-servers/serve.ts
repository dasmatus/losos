import type { Ask, Hint, Said, Start } from "./protocol";
import { texts, untar, type Files } from "./untar";

/* The half that every server's worker shares: it unpacks what it is given,
 * then answers one question after the other. */

/** The names in the file at a path. */
export type Answers = (path: string) => readonly Hint[] | Promise<readonly Hint[]>;

/** Makes a server from its package and a repository's code. */
export type Open = (server: Files, code: Map<string, string>) => Answers | Promise<Answers>;

interface Worker {
  onmessage: ((event: MessageEvent) => void) | null;
  postMessage(said: Said): void;
}

export function serve(open: Open): void {
  const worker = globalThis as unknown as Worker;
  const broken = (error: unknown) => worker.postMessage({ broken: String(error) });
  worker.onmessage = (first: MessageEvent<Start>) => {
    const { server, sources } = first.data;
    const opened = Promise.all([untar(server), untar(sources)]).then(([tools, code]) => open(tools, texts(code)));
    opened.then(() => worker.postMessage({ ready: true }), broken);
    let last: Promise<unknown> = opened;
    worker.onmessage = ({ data: { id, path } }: MessageEvent<Ask>) => {
      last = last.then(async () => {
        const answers = await opened;
        worker.postMessage({ id, hints: await answers(path) });
      });
      last.catch(broken);
    };
  };
}

/** Runs a script of the server's package in this worker. */
export function run(script: Uint8Array | undefined): void {
  if (script === undefined) throw new Error("the package has no such script");
  const address = URL.createObjectURL(new Blob([script as BlobPart], { type: "text/javascript" }));
  (globalThis as unknown as { importScripts(address: string): void }).importScripts(address);
  URL.revokeObjectURL(address);
}
