/* The Gemma BPE tokeniser (tokenizer.json of Gemma 3 270M), in plain
 * TypeScript. The shipped JSON has model.type BPE, byte_fallback, fuse_unk,
 * no pre-tokeniser; the only normalisation is every space becoming "▁"
 * (U+2581); merges are [left, right] pairs in rank order; vocab maps
 * string→id; added_tokens lists the specials. BPE runs on a whole
 * normalised segment; characters not in vocab are split into their UTF-8
 * bytes as <0xNN> tokens. Special tokens are inserted as ids, never
 * tokenised as text. */

const SPACE = "▁"; // U+2581, what a space becomes before BPE
const BYTE_TOKEN = /^<0x([0-9A-Fa-f]{2})>$/;
const SEP = "\u0000"; // cannot occur in a token; keys `${left}\0${right}`

interface AddedToken {
  id: number;
  content: string;
}

interface TokenizerJson {
  model: {
    type?: string;
    vocab?: Record<string, number>;
    merges?: ([string, string] | string)[];
    unk_token?: string | null;
  };
  added_tokens?: AddedToken[];
}

/* A symbol in the BPE list. */
interface Node {
  symbol: string;
  prev: Node | null;
  next: Node | null;
  version: number;
  dead: boolean;
}

/* A candidate merge on the heap: merge `a`+`b` at `rank`. */
interface Candidate {
  rank: number;
  order: number;
  a: Node;
  b: Node;
  aVersion: number;
  bVersion: number;
}

function less(x: Candidate, y: Candidate): boolean {
  return x.rank < y.rank || (x.rank === y.rank && x.order < y.order);
}

/* Smallest first. */
class MinHeap {
  private items: Candidate[] = [];

  push(item: Candidate): void {
    const items = this.items;
    items.push(item);
    let at = items.length - 1;
    while (at > 0) {
      const parent = (at - 1) >> 1;
      if (!less(items[at]!, items[parent]!)) break;
      [items[at], items[parent]] = [items[parent]!, items[at]!];
      at = parent;
    }
  }

  pop(): Candidate | undefined {
    const items = this.items;
    const top = items[0];
    if (top === undefined) return undefined;
    const last = items.pop()!;
    if (items.length > 0) {
      items[0] = last;
      let at = 0;
      for (;;) {
        const left = at * 2 + 1;
        const right = left + 1;
        let smallest = at;
        if (left < items.length && less(items[left]!, items[smallest]!)) smallest = left;
        if (right < items.length && less(items[right]!, items[smallest]!)) smallest = right;
        if (smallest === at) break;
        [items[at], items[smallest]] = [items[smallest]!, items[at]!];
        at = smallest;
      }
    }
    return top;
  }
}

const utf8 = new TextEncoder();
const utf8Out = new TextDecoder("utf-8");

/* The whole `text`, space-normalised, as one BPE symbol list. */
function symbols(text: string, vocab: Map<string, number>): Node[] {
  const out: Node[] = [];
  let prev: Node | null = null;
  const push = (symbol: string): void => {
    const node: Node = { symbol, prev, next: null, version: 0, dead: false };
    if (prev !== null) prev.next = node;
    prev = node;
    out.push(node);
  };
  const byteName = (b: number): string => `<0x${b.toString(16).toUpperCase().padStart(2, "0")}>`;
  for (const ch of text.replaceAll(" ", SPACE)) {
    if (vocab.has(ch)) {
      push(ch);
      continue;
    }
    // Characters not in vocab become their UTF-8 bytes as <0xNN> tokens.
    for (const b of utf8.encode(ch)) push(byteName(b));
  }
  return out;
}

/* The token ids of one normalised BPE run. */
function bpe(text: string, vocab: Map<string, number>, rank: Map<string, number>, unkId: number): number[] {
  const first = symbols(text, vocab);
  const head = first[0];
  if (head === undefined) return [];
  const heap = new MinHeap();
  let order = 0;
  const offer = (a: Node | null, b: Node | null): void => {
    if (a === null || b === null || a.dead || b.dead || a.next !== b) return;
    const r = rank.get(a.symbol + SEP + b.symbol);
    if (r === undefined) return;
    heap.push({ rank: r, order: order++, a, b, aVersion: a.version, bVersion: b.version });
  };
  for (let i = 0; i + 1 < first.length; i += 1) offer(first[i] ?? null, first[i + 1] ?? null);
  for (;;) {
    const cand = heap.pop();
    if (cand === undefined) break;
    const { a, b } = cand;
    if (a.dead || b.dead || a.next !== b || a.version !== cand.aVersion || b.version !== cand.bVersion) continue;
    // Merge `b` into `a`.
    a.symbol += b.symbol;
    a.version += 1;
    b.dead = true;
    b.version += 1;
    a.next = b.next;
    if (a.next !== null) a.next.prev = a;
    offer(a.prev, a);
    offer(a, a.next);
  }
  // Walk the list in order. The first node is never removed: merges happen
  // into `a`, and `a` before it would have to remove it as `b` first.
  const ids: number[] = [];
  for (let node: Node | null = head; node !== null; node = node.next) {
    if (node.dead) continue;
    const id = vocab.get(node.symbol);
    if (id !== undefined) {
      ids.push(id);
      continue;
    }
    // Fall back to bytes, then to <unk>, as byte_fallback asks.
    let any = false;
    for (const byte of utf8.encode(node.symbol.replaceAll(SPACE, " "))) {
      const byteId = vocab.get(`<0x${byte.toString(16).toUpperCase().padStart(2, "0")}>`);
      if (byteId !== undefined) {
        ids.push(byteId);
        any = true;
      }
    }
    if (!any) ids.push(unkId);
  }
  return ids;
}

export class GemmaTokenizer {
  private vocab = new Map<string, number>();
  private idToToken = new Map<number, string>();
  private ranks: Map<string, number> | null = null;
  private merges: [string, string][] = [];
  private unkId: number;

  private constructor(json: TokenizerJson) {
    const model = json.model ?? {};
    for (const [token, id] of Object.entries(model.vocab ?? {})) {
      this.vocab.set(token, id);
      this.idToToken.set(id, token);
    }
    for (const token of json.added_tokens ?? []) this.idToToken.set(token.id, token.content);
    for (const pair of model.merges ?? []) {
      if (Array.isArray(pair)) this.merges.push([pair[0] ?? "", pair[1] ?? ""]);
      else {
        // Older HF files write merges as "a b"; Gemma's own is [a, b].
        const at = pair.indexOf(" ");
        if (at > 0) this.merges.push([pair.slice(0, at), pair.slice(at + 1)]);
      }
    }
    this.unkId = this.vocab.get(model.unk_token ?? "<unk>") ?? 0;
  }

  static fromJson(json: unknown): GemmaTokenizer {
    return new GemmaTokenizer((json ?? {}) as TokenizerJson);
  }

  /* Built once, lazily; keyed with a separator that cannot occur. */
  private rankMap(): Map<string, number> {
    if (this.ranks === null) {
      const ranks = new Map<string, number>();
      for (const [i, [left, right]] of this.merges.entries()) ranks.set(left + SEP + right, i);
      this.ranks = ranks;
    }
    return this.ranks;
  }

  encode(text: string): number[] {
    if (text === "") return [];
    return bpe(text, this.vocab, this.rankMap(), this.unkId);
  }

  decode(ids: number[]): string {
    let out = "";
    let bytes: number[] = [];
    let lastUnk = false;
    const flushBytes = (): void => {
      lastUnk = false;
      if (bytes.length === 0) return;
      out += utf8Out.decode(new Uint8Array(bytes)).replaceAll(SPACE, " ");
      bytes = [];
    };
    const unkToken = this.idToToken.get(this.unkId) ?? "<unk>";
    for (const id of ids) {
      const token = this.idToToken.get(id) ?? "";
      const byte = BYTE_TOKEN.exec(token);
      if (byte !== null) {
        lastUnk = false;
        bytes.push(Number.parseInt(byte[1]!, 16));
        continue;
      }
      flushBytes();
      if (id === this.unkId) {
        // `fuse_unk`: consecutive unknowns are one.
        if (!lastUnk) out += unkToken.replaceAll(SPACE, " ");
        lastUnk = true;
        continue;
      }
      out += token.replaceAll(SPACE, " ");
      lastUnk = false;
    }
    flushBytes();
    return out;
  }

  /* A streaming decoder over ids; `push` returns text that is certainly
   * complete, `flush` releases what is left at the end. */
  streaming(): StreamingDecoder {
    return new StreamingDecoder(this.idToToken);
  }
}

/* Feed ids in; get out only complete UTF-8 text. Byte-fallback tokens may
 * split a character; half a character is held back until the rest arrives.
 * Specials and ordinary tokens are emitted as soon as any byte run ends. */
export class StreamingDecoder {
  private pendingBytes: number[] = [];

  constructor(private idToToken: Map<number, string>) {}

  push(ids: number[]): string {
    let out = "";
    for (const id of ids) {
      const token = this.idToToken.get(id) ?? "";
      const byte = BYTE_TOKEN.exec(token);
      if (byte !== null) {
        this.pendingBytes.push(Number.parseInt(byte[1]!, 16));
        out += this.drainBytes(false);
        continue;
      }
      out += this.drainBytes(true); // byte run ended
      out += token.replaceAll(SPACE, " ");
    }
    return out;
  }

  flush(): string {
    return this.drainBytes(true);
  }

  /* Release complete UTF-8 from pending bytes; when `end`, release what
   * remains (incomplete sequences become U+FFFD). */
  private drainBytes(end: boolean): string {
    if (this.pendingBytes.length === 0) return "";
    if (!end) {
      const bytes = this.pendingBytes;
      const take = completeUtf8Prefix(bytes);
      if (take === 0) return "";
      const done = bytes.splice(0, take);
      return utf8Out.decode(new Uint8Array(done)).replaceAll(SPACE, " ");
    }
    const rest = this.pendingBytes;
    this.pendingBytes = [];
    return utf8Out.decode(new Uint8Array(rest)).replaceAll(SPACE, " ");
  }
}

/* The length of the longest prefix of `bytes` that is complete UTF-8. */
function completeUtf8Prefix(bytes: number[]): number {
  let i = 0;
  while (i < bytes.length) {
    const b = bytes[i]!;
    let need: number;
    if (b < 0x80) need = 1;
    else if (b >= 0xc2 && b <= 0xdf) need = 2;
    else if (b >= 0xe0 && b <= 0xef) need = 3;
    else if (b >= 0xf0 && b <= 0xf4) need = 4;
    else return i; // invalid byte; emit what came before
    if (i + need > bytes.length) return i; // incomplete at the end
    for (let j = 1; j < need; j += 1) {
      const c = bytes[i + j]!;
      if ((c & 0xc0) !== 0x80) return i;
    }
    i += need;
  }
  return i;
}
