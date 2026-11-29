/**
 * LosOS Tag per-bot model picker (chat-specific; not shared with any
 * other domain). Ranked shortlist of **fast self-hostable Unsloth**
 * models, **highest tokens-per-second first**, from whichllm
 * (https://github.com/Andyyyy64/whichllm).
 *
 * Source: whichllm v0.6.8 prebuilt daily index
 * `https://andyyyy64.github.io/whichllm/index/v1/index.json.gz`
 * (`built_at` 2026-11-28T11:50:50Z; `uvx whichllm@latest --cpu-only
 * --profile any --json` run on the appliance's own hardware; plus
 * whichllm `tests/golden/top_picks.md` cpu archetypes, captured
 * 2026-11-01). Access date 2026-11-29. Speeds are whichllm ESTIMATES
 * from memory bandwidth, not measurements of this box; quant shown.
 * Only models self-hostable with Unsloth (Unsloth Dynamic GGUF /
 * llama.cpp-compatible weights on our own infrastructure, loopback,
 * keyless) are listed. Nothing hosted. The full per-box ranking is
 * `uvx whichllm@latest` on the box; `docs/tag-unsloth.md`.
 *
 * `id` is the Unsloth `/v1/models` id / GGUF repo; empty = box default.
 */

export interface UnslothModelChoice {
  /** Unsloth `/v1/models` id / GGUF repo id. */
  id: string;
  /** whichllm estimated tokens/sec (CPU-only, conservative quant). */
  tps: number;
  /** whichllm quant shown for the TPS figure. */
  quant: string;
  /** whichllm quality score, for context only — TPS is ranked first. */
  score: number;
  /** Supports a thinking trace on the self-hosted Unsloth endpoint. */
  thinking: boolean;
  /** Supports native OpenAI tool/function calling on the endpoint. */
  tools: boolean;
}

/** Highest TPS first (ordered by `tps`, descending). */
export const UNSLOTH_MODELS: UnslothModelChoice[] = [
  { id: "unsloth/gemma-3-270m-it-GGUF", tps: 61.2, quant: "Q8_0", score: 16.4, thinking: false, tools: false },
  { id: "unsloth/Qwen3.5-0.8B-GGUF", tps: 37.9, quant: "Q3_K_M", score: 21.0, thinking: true, tools: true },
  { id: "unsloth/Qwen3.5-2B-GGUF", tps: 26.0, quant: "Q4_K_M", score: 27.8, thinking: true, tools: true },
  { id: "unsloth/gemma-3-1b-it-GGUF", tps: 25.0, quant: "IQ4_XS", score: 22.7, thinking: false, tools: false },
  { id: "unsloth/DeepSeek-R1-Distill-Qwen-1.5B-GGUF", tps: 19.3, quant: "Q3_K_M", score: 17.0, thinking: true, tools: false },
  { id: "unsloth/Qwen3.5-4B-GGUF", tps: 10.6, quant: "Q5_K_M", score: 32.0, thinking: true, tools: true },
];

/** Keep the list ordered highest-TPS-first for the picker. */
export function unslothModelsByTps(): UnslothModelChoice[] {
  return [...UNSLOTH_MODELS].sort((a, b) => b.tps - a.tps);
}

/**
 * Default for the built-in `@LosOS` bot. The raw #1-TPS row
 * (`unsloth/gemma-3-270m-it-GGUF`, 61.2 tok/s) emits no thinking trace
 * and no native tool calls; this is the **highest-TPS self-hostable
 * Unsloth model that supports both thinking traces and native tool
 * calling**. A bot may pick any row; per-bot `model`.
 */
export const DEFAULT_UNSLOTH_MODEL = "unsloth/Qwen3.5-0.8B-GGUF";
