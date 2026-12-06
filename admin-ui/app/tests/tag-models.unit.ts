/* The assistants' model picker (src/chat/unsloth-models.ts): every row is
 * an Ollama tag the box's own Ollama can pull, the default is the one
 * `losos.tag.model` defaults to, and an assistant saved with an Unsloth
 * repository name before the move still shows as its Ollama tag.
 *
 *   bun tests/tag-models.unit.ts
 */

import assert from './assert.ts';
import { DEFAULT_UNSLOTH_MODEL, UNSLOTH_MODELS, ollamaModelId, unslothModelsByTps } from '../src/chat/unsloth-models.ts';

assert.equal(DEFAULT_UNSLOTH_MODEL, 'qwen3.5:0.8b');
for (const model of UNSLOTH_MODELS) {
  assert.match(model.id, /^[a-z0-9.-]+:[a-z0-9.]+$/, model.id);
}
assert.ok(UNSLOTH_MODELS.some((model) => model.id === DEFAULT_UNSLOTH_MODEL));

// Fastest first.
const tps = unslothModelsByTps().map((model) => model.tps);
assert.deepEqual(tps, [...tps].sort((a, b) => b - a));

// Old names read as their tags; anything else passes through.
assert.equal(ollamaModelId('unsloth/Qwen3.5-0.8B-GGUF'), 'qwen3.5:0.8b');
assert.equal(ollamaModelId('unsloth/Qwen3.5-2B-GGUF'), 'qwen3.5:2b');
assert.equal(ollamaModelId(' unsloth/gemma-3-1b-it-GGUF '), 'gemma3:1b');
assert.equal(ollamaModelId('qwen3.5:4b'), 'qwen3.5:4b');
assert.equal(ollamaModelId(null), '');
assert.equal(ollamaModelId(undefined), '');

console.log('tag-models: ok');
