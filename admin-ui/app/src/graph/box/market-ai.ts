/* Made by scripts/graph.ts from backend/graphql/market-ai.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { ChatAnswer, LlmModels, MarketLlmChatInput, MarketLlmModelsInput, MarketTapConfirm, MarketTapConfirmInput, MarketTapQuoteInput, MarketTapStop, MarketTapStopInput, TapQuote } from "./market-ai-types";

/** The models on the mesh, this box's meters, balances and lending. */
export function marketLlmModels<T = LlmModels>(given: { input?: MarketLlmModelsInput | null } = {}, options: AskOptions = {}): Promise<T> {
  return box.ask("marketLlmModels", "mutation marketLlmModels($input: MarketLlmModelsInput) { marketLlmModels(input: $input) { available reason network feeBps models { id name needMib context priceIn priceOut licence lentMib group boxes } meters { id model network state reason wallet spendPerHour boxes group requests tokensIn tokensOut billedE6 paid createdAt } wallets { network wallet balance asked notBefore available runwaySecs low } lending { paid owed model group lentMib } noticeSecs minSpendPerHour maxSpendPerHour } }", given, options);
}

/** One request to a model running on the mesh, billed on its meter. */
export function marketLlmChat<T = ChatAnswer>(given: { input: MarketLlmChatInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketLlmChat", "mutation marketLlmChat($input: MarketLlmChatInput!) { marketLlmChat(input: $input) { content finishReason tokensIn tokensOut costE6 billedE6 } }", given, options);
}

/** Quote a meter for a model on the mesh. */
export function marketTapQuote<T = TapQuote>(given: { input: MarketTapQuoteInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketTapQuote", "mutation marketTapQuote($input: MarketTapQuoteInput!) { marketTapQuote(input: $input) { meter model network chain { network name family chain_id usdc pay treasury } feeBps spendPerHour taps { id key seller rate } openBefore } }", given, options);
}

/** Say a wallet opened a meter's taps, so it starts. */
export function marketTapConfirm<T = MarketTapConfirm>(given: { input: MarketTapConfirmInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketTapConfirm", "mutation marketTapConfirm($input: MarketTapConfirmInput!) { marketTapConfirm(input: $input) { meter state } }", given, options);
}

/** Stop a meter. */
export function marketTapStop<T = MarketTapStop>(given: { input: MarketTapStopInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketTapStop", "mutation marketTapStop($input: MarketTapStopInput!) { marketTapStop(input: $input) { meter state } }", given, options);
}
