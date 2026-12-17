/* The XLM-RoBERTa Unigram tokenizer: best segmentation by score, unknown
 * characters, <s> and </s>, truncation with the wrappers counted.
 *   bun tests/sensitive-tokenizer.unit.ts */

import assert from './assert.ts';
import {
  TokenId,
  Tuning,
  UnigramTokenizer,
  type UnigramVocab,
} from '../src/chat/sensitive/tokenizer.ts';

function tok(vocab: UnigramVocab, unkId: number = TokenId.Unk): UnigramTokenizer {
  return new UnigramTokenizer(vocab, unkId);
}

const SPECIALS: UnigramVocab = [["<s>", 0], ["<pad>", 0], ["</s>", 0], ["<unk>", 0]];
assert.equal(TokenId.Bos, 0);
assert.equal(TokenId.Pad, 1);
assert.equal(TokenId.Eos, 2);
assert.equal(TokenId.Unk, 3);
assert.equal(Tuning.MaxLength, 256);

/* Viterbi picks the best-scoring segmentation, not the first or shortest. */
{
  const t = tok([...SPECIALS, ["▁hel", -4], ["lo", -4], ["▁hello", -1]]);
  assert.deepEqual(t.pieces("hello").map((p) => p.piece), ["▁hello"], 'a single higher-scoring piece wins');
  assert.deepEqual(t.pieces("hello").map((p) => p.id), [6]);
}
{
  // Only the two-piece path exists; Viterbi finds it.
  const t = tok([...SPECIALS, ["▁hel", -1], ["lo", -1], ["▁hello", -5], ["▁", -5]]);
  assert.deepEqual(t.pieces("hello").map((p) => p.piece), ["▁hel", "lo"]);
}
{
  // Between two ways through, the summed score decides.
  const t = tok([...SPECIALS, ["▁a", -1], ["▁ab", -1], ["b", -1], ["▁abc", -3], ["c", -3], ["▁", -5]]);
  assert.deepEqual(t.pieces("ab").map((p) => p.piece), ["▁ab"], 'score -1 beats -1 + -1? no: -1 alone wins');
}
{
  const t = tok([...SPECIALS, ["▁a", -1], ["▁ab", -1], ["b", -1], ["▁", -5]]);
  // ▁a + b = -1 + -1 = -2 vs ▁ab = -1: ▁ab wins.
  assert.deepEqual(t.pieces("ab").map((p) => p.piece), ["▁ab"]);
}
{
  const t = tok([...SPECIALS, ["▁a", -1], ["▁ab", -3], ["b", -1], ["▁", -5]]);
  // ▁a + b = -1 + -1 = -2 vs ▁ab = -3: two pieces win.
  assert.deepEqual(t.pieces("ab").map((p) => p.piece), ["▁a", "b"]);
}
{
  // Spaces -> ▁, a leading ▁ is prepended, NFKC normalisation.
  const t = tok([...SPECIALS, ["▁hello", -1], ["▁world", -1], ["▁", -3]]);
  assert.deepEqual(t.pieces("hello world").map((p) => p.piece), ["▁hello", "▁world"]);
  assert.deepEqual(t.pieces("hello  world").map((p) => p.piece), ["▁hello", "▁world"], 'collapsed/replace spaces');
}

/* Unknown characters -> unk_id. */
{
  const t = tok([...SPECIALS, ["▁hello", -1]]);
  const pieces = t.pieces("hello ✨");
  assert.ok(pieces.some((p) => p.id === TokenId.Unk), 'unknown char emits unk_id');
  assert.ok(!pieces.some((p) => p.piece.includes("✨") && p.id !== TokenId.Unk));
  assert.ok(t.encode("hello ✨").includes(TokenId.Unk));
  assert.ok(t.encode("✨").includes(TokenId.Unk));
}
{
  const t = tok([...SPECIALS, ["▁a", -1]], 3);
  assert.ok(t.encode("✨a").includes(TokenId.Unk));
}

/* <s> / </s> wrapping. */
{
  const t = tok([...SPECIALS, ["▁hello", -1], ["▁world", -1], ["▁", -3]]);
  const ids = t.encode("hello world");
  assert.equal(ids[0], TokenId.Bos);
  assert.equal(ids.at(-1), TokenId.Eos);
  assert.equal(ids.filter((x) => x === TokenId.Bos).length, 1);
  assert.equal(ids.filter((x) => x === TokenId.Eos).length, 1);
  assert.deepEqual(t.encode(""), [TokenId.Bos, TokenId.Eos]);
}

/* Truncation: max length incl. <s> and </s>. */
{
  const t = tok([...SPECIALS, ["▁a", -1], ["▁", -3]]);
  const short = t.encode("a a a", 4);
  assert.equal(short.length, 4);
  assert.equal(short[0], TokenId.Bos);
  assert.equal(short.at(-1), TokenId.Eos);

  const full = t.encode(Array(300).fill("a").join(" "));
  assert.equal(full.length, Tuning.MaxLength);
  assert.equal(full[0], TokenId.Bos);
  assert.equal(full.at(-1), TokenId.Eos);

  const truncated = t.encode(Array(300).fill("a").join(" "), 8);
  assert.equal(truncated.length, 8);
  assert.equal(truncated[0], TokenId.Bos);
  assert.equal(truncated.at(-1), TokenId.Eos);
}
{
  // Truncation drops pieces from the end, keeping <s> ... </s>.
  const t = tok([...SPECIALS, ["▁a", -1], ["▁b", -1], ["▁c", -1]]);
  const ids = t.encode("a b c a b c", 5);
  const inner = t.pieces("a b c a b c").map((p) => p.id);
  assert.deepEqual(ids, [TokenId.Bos, ...inner.slice(0, 3), TokenId.Eos]);
}

console.log('sensitive-tokenizer: ok');
