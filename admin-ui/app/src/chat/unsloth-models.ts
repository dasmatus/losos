/**
 * LosOS Tag per-assistant model picker (chat-specific; not shared with any
 * other domain). Ranked shortlist of small models the box's own Ollama
 * can run, **highest tokens-per-second first**. The assistants ask that
 * Ollama on loopback (`losos.tag.url`, modules/tag.nix), so `id` is an
 * Ollama library tag: the box pulls the default with its other models,
 * and any other row on an assistant's first ask. Nothing is hosted.
 *
 * Speeds are whichllm v0.6.8 ESTIMATES for the same weights on the
 * appliance's CPU (https://github.com/Andyyyy64/whichllm, index built
 * 2026-11-28, accessed 2026-11-29), from memory bandwidth, not
 * measurements of this box; the quant shown is the one estimated.
 *
 * The names were Unsloth GGUF repositories before the assistants moved
 * to Ollama; `ollamaModelId` reads an assistant saved with one of those
 * as the matching tag, the same table as `ollama_model` in
 * backend/src/tag/unsloth.rs. `id` empty = box default.
 */

export interface UnslothModelChoice {
  /** Ollama library tag. */
  id: string;
  /** whichllm estimated tokens/sec (CPU-only, conservative quant). */
  tps: number;
  /** whichllm quant shown for the TPS figure. */
  quant: string;
  /** whichllm quality score, for context only — TPS is ranked first. */
  score: number;
  /** Supports a thinking trace (Ollama capability `thinking`). */
  thinking: boolean;
  /** Supports native tool calling (Ollama capability `tools`). */
  tools: boolean;
}

/** Highest TPS first (ordered by `tps`, descending). */
export const UNSLOTH_MODELS: UnslothModelChoice[] = [
  { id: "gemma3:270m", tps: 61.2, quant: "Q8_0", score: 16.4, thinking: false, tools: false },
  { id: "qwen3.5:0.8b", tps: 37.9, quant: "Q3_K_M", score: 21.0, thinking: true, tools: true },
  { id: "qwen3.5:2b", tps: 26.0, quant: "Q4_K_M", score: 27.8, thinking: true, tools: true },
  { id: "gemma3:1b", tps: 25.0, quant: "IQ4_XS", score: 22.7, thinking: false, tools: false },
  { id: "deepseek-r1:1.5b", tps: 19.3, quant: "Q3_K_M", score: 17.0, thinking: true, tools: false },
  { id: "qwen3.5:4b", tps: 10.6, quant: "Q5_K_M", score: 32.0, thinking: true, tools: true },
];

/** The Unsloth GGUF ids assistants were saved with, and their Ollama tags. */
const LEGACY_IDS: Record<string, string> = {
  "unsloth/gemma-3-270m-it-GGUF": "gemma3:270m",
  "unsloth/Qwen3.5-0.8B-GGUF": "qwen3.5:0.8b",
  "unsloth/Qwen3.5-2B-GGUF": "qwen3.5:2b",
  "unsloth/gemma-3-1b-it-GGUF": "gemma3:1b",
  "unsloth/DeepSeek-R1-Distill-Qwen-1.5B-GGUF": "deepseek-r1:1.5b",
  "unsloth/Qwen3.5-4B-GGUF": "qwen3.5:4b",
};

/** An assistant's saved model as the Ollama tag the box asks. */
export function ollamaModelId(id: string | null | undefined): string {
  const trimmed = (id ?? "").trim();
  return LEGACY_IDS[trimmed] ?? trimmed;
}

/** Keep the list ordered highest-TPS-first for the picker. */
export function unslothModelsByTps(): UnslothModelChoice[] {
  return [...UNSLOTH_MODELS].sort((a, b) => b.tps - a.tps);
}

/**
 * Label for the picker's empty "Box default" row, and the built-in
 * `@LosOS` assistant's fallback when an assistant names no model of its
 * own. Must stay in lock-step with `losos.tag.model`: Qwen 3.5 0.8B,
 * a small model with vision, tools and thinking. Any row of
 * `UNSLOTH_MODELS` may be picked per assistant.
 */
export const DEFAULT_UNSLOTH_MODEL = "qwen3.5:0.8b";
