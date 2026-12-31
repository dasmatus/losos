/* Files as the `.tar.gz` that npm and `git archive` make, for the checks of
 * the language servers. A long path goes in a header of its own. */

enum Tar {
  Block = 512,
  Name = 100,
}

function entry(name: string, kind: string, body: Uint8Array): Uint8Array {
  const whole = new Uint8Array(Tar.Block + Math.ceil(body.length / Tar.Block) * Tar.Block);
  const put = (text: string, at: number) => whole.set(new TextEncoder().encode(text), at);
  put(name.slice(0, Tar.Name), 0);
  put(body.length.toString(8).padStart(11, '0'), 124);
  put(kind, 156);
  whole.set(body, Tar.Block);
  return whole;
}

function longPath(path: string): Uint8Array {
  const rest = ` path=${path}\n`;
  let length = rest.length;
  while (`${length}${rest}`.length !== length) length = `${length}${rest}`.length;
  return entry('pax', 'x', new TextEncoder().encode(`${length}${rest}`));
}

export function tarred(files: Record<string, string>): Uint8Array {
  const parts = Object.entries(files).flatMap(([path, text]) => {
    const file = entry(path, '0', new TextEncoder().encode(text));
    return path.length > Tar.Name ? [longPath(path), file] : [file];
  });
  const whole = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 2 * Tar.Block));
  let at = 0;
  for (const part of parts) {
    whole.set(part, at);
    at += part.length;
  }
  return whole;
}

export function packed(files: Record<string, string>): ArrayBuffer {
  return Bun.gzipSync(tarred(files) as Uint8Array<ArrayBuffer>).buffer as ArrayBuffer;
}
