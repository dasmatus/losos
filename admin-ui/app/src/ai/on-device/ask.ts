/* The on-device feature entry points, ready for the UI (step 2): Ask AI
 * and issue breakdown / summary answered by Gemma 3 270M in this page's
 * worker. Prompts are the box's (prompt.ts); answers match the box's
 * shapes. Nothing read leaves the device. */

import { fetchBytes } from "../../voice/files";
import { onDeviceAi, AI_CACHE } from "./engine";
import {
  type AskSource,
  type IssueAiTask,
  type IssueForAi,
  askAiPrompt,
  issueBreakdownPrompt,
  issueSummaryPrompt,
  steps,
} from "./prompt";
import { GemmaTokenizer } from "./tokenizer";

/** The longest answer, in tokens; the box's own caps. */
export const ASK_MAX_TOKENS = 256;
export const ISSUE_BREAKDOWN_MAX_TOKENS = 200;
export const ISSUE_SUMMARY_MAX_TOKENS = 160;

const BASE = `${(import.meta.env?.BASE_URL ?? "/")}`;
const TOKENIZER_URL = `${BASE}ai-model/tokenizer.json`;

let tokPromise: Promise<GemmaTokenizer> | null = null;

/* The tokeniser, from the model's own tokenizer.json; loaded once. */
function tokenizer(): Promise<GemmaTokenizer> {
  tokPromise ??= (async () => {
    const bytes = await fetchBytes(TOKENIZER_URL, undefined, AI_CACHE);
    return GemmaTokenizer.fromJson(JSON.parse(new TextDecoder().decode(bytes)));
  })();
  tokPromise.catch(() => {
    tokPromise = null;
  });
  return tokPromise;
}

export interface AskOnDeviceOptions {
  signal?: AbortSignal;
  onText?: (delta: string) => void;
}

/* Ask AI on material the person chose to show; `lang` is en, sk or de. */
export async function askOnDevice(
  { question, sources, lang }: { question: string; sources: AskSource[]; lang: string },
  { signal, onText }: AskOnDeviceOptions = {},
): Promise<string> {
  const tok = await tokenizer();
  const { system, user } = askAiPrompt(tok, { question, sources, lang });
  return onDeviceAi().generate({ system, user, maxTokens: ASK_MAX_TOKENS, signal, onText });
}

/* Breakdown or summary for one issue, `{ text, items }` as the box's
 * POST /tracker/issues/{key}/ai answers. */
export async function issueAiOnDevice(issue: IssueForAi, task: IssueAiTask): Promise<{ text: string; items: string[] }> {
  const tok = await tokenizer();
  let prompt: { system: string; user: string };
  let maxTokens: number;
  if (task === "breakdown") {
    prompt = issueBreakdownPrompt(tok, issue);
    maxTokens = ISSUE_BREAKDOWN_MAX_TOKENS;
  } else if (task === "summary") {
    prompt = issueSummaryPrompt(tok, issue);
    maxTokens = ISSUE_SUMMARY_MAX_TOKENS;
  } else {
    throw new Error(`"${String(task)}" is not breakdown or summary.`);
  }
  const reply = await onDeviceAi().generate({ system: prompt.system, user: prompt.user, maxTokens });
  return {
    text: reply.trim(),
    items: task === "breakdown" ? steps(reply) : [],
  };
}
