/* A response's bytes, up to a stated number of them. A sender says how big
 * their file is; only counting what arrives says how big it is. */

export class TooBig extends Error {
  constructor() {
    super("more bytes than allowed");
  }
}

export async function readAtMost(response: Response, most: number): Promise<ArrayBuffer> {
  const said = Number(response.headers.get("Content-Length") ?? 0);
  if (said > most) {
    await response.body?.cancel();
    throw new TooBig();
  }
  const parts: Uint8Array<ArrayBuffer>[] = [];
  let size = 0;
  const reader = response.body?.getReader();
  for (let next = await reader?.read(); next?.done === false; next = await reader?.read()) {
    size += next.value.byteLength;
    if (size > most) {
      await reader?.cancel();
      throw new TooBig();
    }
    parts.push(next.value);
  }
  return new Blob(parts).arrayBuffer();
}
