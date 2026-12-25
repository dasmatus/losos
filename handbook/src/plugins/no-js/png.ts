/// <reference types="bun" />
import type {Rgba} from '../../components/lander/lights';

/** A drawing a cell to a pixel; a cell is a place in the picture's colours. */
export type Cells = {wide: number; high: number; frames: Uint8Array[]};

const bytes = (...numbers: number[]): Uint8Array => {
  const view = new DataView(new ArrayBuffer(numbers.length * 4));
  numbers.forEach((one, index) => view.setUint32(index * 4, one));
  return new Uint8Array(view.buffer);
};

function joined(...parts: Uint8Array[]): Uint8Array {
  const whole = new Uint8Array(parts.reduce((length, part) => length + part.length, 0));
  let at = 0;
  for (const part of parts) {
    whole.set(part, at);
    at += part.length;
  }
  return whole;
}

function chunk(name: string, body: Uint8Array): Uint8Array {
  const named = joined(new TextEncoder().encode(name), body);
  return joined(bytes(body.length), named, bytes(Bun.hash.crc32(named)));
}

/** Writes PNGs of at most 256 colours, and animated ones (APNG), which
 * loop forever. Bun has no picture encoder, and this is all of one. */
export class Png {
  readonly #colours: Rgba[];
  constructor(colours: Rgba[]) {
    this.#colours = colours;
  }

  /** The bits a cell takes: PNG allows 1, 2, 4 and 8. */
  get depth(): number {
    return [1, 2, 4, 8].find((bits) => 2 ** bits >= this.#colours.length)!;
  }

  packed(cells: Uint8Array, wide: number, high: number): Uint8Array {
    const {depth} = this;
    const line = Math.ceil((wide * depth) / 8) + 1;
    const raw = new Uint8Array(line * high);
    cells.forEach((cell, index) => {
      const [column, row] = [index % wide, Math.floor(index / wide)];
      raw[row * line + 1 + Math.floor((column * depth) / 8)] |= cell << (8 - depth - ((column * depth) % 8));
    });
    const deflated = Bun.deflateSync(raw, {level: 9});
    // A zlib stream: two bytes in front, Adler-32 behind.
    return joined(new Uint8Array([0x78, 0xda]), deflated, bytes(Number(Bun.hash.adler32(raw))));
  }

  /** `beat` is how long a frame of an animated one shows, in milliseconds. */
  write({wide, high, frames}: Cells, beat = 0): Uint8Array {
    const parts = [
      new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]),
      chunk('IHDR', joined(bytes(wide, high), new Uint8Array([this.depth, 3, 0, 0, 0]))),
      chunk('PLTE', new Uint8Array(this.#colours.flatMap(([red, green, blue]) => [red, green, blue]))),
      chunk('tRNS', new Uint8Array(this.#colours.map(([, , , alpha]) => Math.round(alpha * 255)))),
    ];
    if (frames.length > 1) parts.push(chunk('acTL', bytes(frames.length, 0)));
    let order = 0;
    frames.forEach((cells, index) => {
      const body = this.packed(cells, wide, high);
      if (frames.length > 1) {
        const wait = new Uint8Array([beat >> 8, beat & 255, 1000 >> 8, 1000 & 255, 0, 0]);
        parts.push(chunk('fcTL', joined(bytes(order++, wide, high, 0, 0), wait)));
      }
      parts.push(index ? chunk('fdAT', joined(bytes(order++), body)) : chunk('IDAT', body));
    });
    return joined(...parts, chunk('IEND', new Uint8Array()));
  }
}
