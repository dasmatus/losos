/* Reads a `.tar.gz`: an npm package, or a repository's code from `git
 * archive`. Both put a path over 100 letters in a header of its own. */

enum Tar {
  Block = 512,
}

export type Files = Map<string, Uint8Array>;

export async function untar(packed: ArrayBuffer): Promise<Files> {
  const stream = new Blob([packed]).stream().pipeThrough(new DecompressionStream("gzip"));
  return readTar(new Uint8Array(await new Response(stream).arrayBuffer()));
}

export function readTar(bytes: Uint8Array): Files {
  const files: Files = new Map();
  const decoder = new TextDecoder();
  const word = (from: number, length: number) => decoder.decode(bytes.subarray(from, from + length)).split("\0")[0] ?? "";
  let longName: string | undefined;
  for (let at = 0; at + Tar.Block <= bytes.length && bytes[at] !== 0; ) {
    const size = Number.parseInt(word(at + 124, 12).trim() || "0", 8);
    const kind = word(at + 156, 1);
    const body = bytes.subarray(at + Tar.Block, at + Tar.Block + size);
    if (kind === "x") longName = paxPath(body) ?? longName;
    else if (kind !== "g") {
      const folder = word(at + 345, 155);
      const name = longName ?? (folder === "" ? word(at, 100) : `${folder}/${word(at, 100)}`);
      if (kind === "0" || kind === "") files.set(name, body);
      longName = undefined;
    }
    at += Tar.Block + Math.ceil(size / Tar.Block) * Tar.Block;
  }
  return files;
}

/** The path in a header made of lines like `30 path=some/where.rs`, each
 *  with its own length in bytes in front. */
function paxPath(body: Uint8Array): string | undefined {
  const decoder = new TextDecoder();
  for (let at = 0; at < body.length; ) {
    const length = Number.parseInt(decoder.decode(body.subarray(at, at + 20)), 10);
    if (!(length > 0)) return undefined;
    const line = decoder.decode(body.subarray(at, at + length - 1));
    const [key, ...value] = line.slice(line.indexOf(" ") + 1).split("=");
    if (key === "path") return value.join("=");
    at += length;
  }
  return undefined;
}

/** Files as text. */
export function texts(files: Files): Map<string, string> {
  const decoder = new TextDecoder();
  return new Map([...files].map(([path, bytes]) => [path, decoder.decode(bytes)]));
}
