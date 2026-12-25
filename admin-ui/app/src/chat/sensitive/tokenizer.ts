export type UnigramVocab = [piece: string, score: number][];

/** XLM-RoBERTa's special token ids. */
export enum TokenId {
  Bos = 0,
  Pad = 1,
  Eos = 2,
  Unk = 3,
}

/** Sizes and scores the segmentation works with. */
export enum Tuning {
  MaxLength = 256,
  UnkPenalty = 10,
  Unreachable = -1e30,
}

/** The piece SentencePiece puts before each word. */
enum Piece {
  Metaspace = "\u2581",
}

export function normalize(text: string): string {
  return text.normalize("NFKC");
}

export function metaspace(text: string): string {
  const normalized = normalize(text);
  if (normalized.trim() === "") return "";
  let s = normalized.replace(/\s+/gu, " ").replace(/ /g, Piece.Metaspace);
  if (!s.startsWith(Piece.Metaspace)) s = Piece.Metaspace + s;
  return s;
}

interface TrieNode {
  children: Map<string, TrieNode>;
  id: number;
  score: number;
  terminal: boolean;
}

function trieNode(): TrieNode {
  return { children: new Map(), id: -1, score: 0, terminal: false };
}

export class UnigramTokenizer {
  private root: TrieNode = trieNode();
  private minScore = 0;
  private unkScore: number;
  readonly #unkId: number;
  readonly #bosId: number;
  readonly #eosId: number;
  readonly #padId: number;
  get padId() { return this.#padId; }
  readonly #size: number;
  get size() { return this.#size; }

  constructor(
    vocab: UnigramVocab,
    unkId: number = TokenId.Unk,
    opts: { bosId?: number; eosId?: number; padId?: number } = {},
  ) {
    this.#unkId = unkId;
    this.#bosId = opts.bosId ?? TokenId.Bos;
    this.#eosId = opts.eosId ?? TokenId.Eos;
    this.#padId = opts.padId ?? TokenId.Pad;
    this.#size = vocab.length;
    let minScore = 0;
    let sawPiece = false;
    vocab.forEach(([piece, score], id) => {
      if (!sawPiece || score < minScore) {
        minScore = score;
        sawPiece = true;
      }
      if (piece === "") return;
      let node = this.root;
      for (const ch of Array.from(piece)) {
        let next = node.children.get(ch);
        if (next === undefined) {
          next = trieNode();
          node.children.set(ch, next);
        }
        node = next;
      }
      node.terminal = true;
      node.id = id;
      node.score = score;
    });
    this.minScore = sawPiece ? minScore : -Tuning.UnkPenalty;
    this.unkScore = this.minScore - Tuning.UnkPenalty;
  }

  encode(text: string, maxLength: number = Tuning.MaxLength): number[] {
    const ids = this.pieces(text).map((p) => p.id);
    const room = Math.max(0, maxLength - 2);
    const truncated = ids.slice(0, room);
    return [this.#bosId, ...truncated, this.#eosId];
  }

  pieces(text: string): { id: number; piece: string; score: number }[] {
    const s = metaspace(text);
    const chars = Array.from(s);
    const n = chars.length;
    if (n === 0) return [];
    const bestScore: number[] = new Array<number>(n + 1).fill(Tuning.Unreachable);
    const bestPrev: number[] = new Array<number>(n + 1).fill(-1);
    const bestId: number[] = new Array<number>(n + 1).fill(-1);
    const bestPiece: string[] = new Array<string>(n + 1).fill("");
    bestScore[0] = 0;
    for (let i = 0; i < n; i++) {
      const here = bestScore[i];
      if (here === Tuning.Unreachable || here === undefined) continue;
      const base = here;
      const unkCandidate = base + this.unkScore;
      if (unkCandidate > (bestScore[i + 1] ?? Tuning.Unreachable)) {
        bestScore[i + 1] = unkCandidate;
        bestPrev[i + 1] = i;
        bestId[i + 1] = this.#unkId;
        bestPiece[i + 1] = chars[i] ?? "";
      }
      let node = this.root;
      let acc = "";
      for (let j = i; j < n; j++) {
        const ch = chars[j];
        if (ch === undefined) break;
        acc += ch;
        const next = node.children.get(ch);
        if (next === undefined) break;
        node = next;
        if (node.terminal) {
          const candidate = base + node.score;
          const at = j + 1;
          if (candidate > (bestScore[at] ?? Tuning.Unreachable)) {
            bestScore[at] = candidate;
            bestPrev[at] = i;
            bestId[at] = node.id;
            bestPiece[at] = acc;
          }
        }
      }
    }
    const out: { id: number; piece: string; score: number }[] = [];
    let at = n;
    while (at > 0) {
      const from = bestPrev[at] ?? -1;
      if (from < 0) {
        out.push({ id: this.#unkId, piece: chars[at - 1] ?? "", score: this.unkScore });
        at -= 1;
        continue;
      }
      const id = bestId[at] ?? this.#unkId;
      out.push({ id, piece: bestPiece[at] ?? "", score: id === this.#unkId ? this.unkScore : 0 });
      at = from;
    }
    out.reverse();
    return out;
  }
}

export function tokenizerFromJson(json: unknown, unkIdFallback: number = TokenId.Unk): UnigramTokenizer {
  const model = (json as { model?: { type?: string; vocab?: UnigramVocab; unk_id?: number | null } })?.model ?? {};
  const vocab = Array.isArray(model.vocab) ? model.vocab : [];
  const unkId = typeof model.unk_id === "number" ? model.unk_id : unkIdFallback;
  return new UnigramTokenizer(vocab, unkId);
}

export function tokenize(text: string, tokenizer: UnigramTokenizer, maxLength: number = Tuning.MaxLength): number[] {
  return tokenizer.encode(text, maxLength);
}
