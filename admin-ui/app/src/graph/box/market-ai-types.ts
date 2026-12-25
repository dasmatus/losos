/* Made by scripts/graph.ts from backend/graphql/market-ai.graphql: change that. */

export interface LlmModels {
  available: boolean;
  reason: string | null;
  network: string | null;
  feeBps: number | null;
  models: LlmModel[] | null;
  meters: LlmMeter[] | null;
  wallets: LlmWallet[] | null;
  lending: LlmLending | null;
  noticeSecs: number | null;
  minSpendPerHour: string | null;
  maxSpendPerHour: string | null;
}

export interface LlmModel {
  id: string;
  name: string;
  /** Memory the boxes running it must lend together, MiB. */
  needMib: number;
  /** Context length, tokens. */
  context: number;
  /** Base units per million prompt tokens. */
  priceIn: string;
  /** Base units per million answer tokens. */
  priceOut: string;
  licence: string;
  /** Memory the boxes lending now offer together, MiB. */
  lentMib: number;
  group: string | null;
  boxes: number | null;
}

export interface LlmMeter {
  id: string;
  model: string;
  network: string;
  state: string;
  /** Why it ended, in the edge's words. */
  reason: string | null;
  wallet: string | null;
  spendPerHour: string;
  boxes: number;
  group: string | null;
  requests: number;
  tokensIn: number;
  tokensOut: number;
  billedE6: string;
  paid: string;
  createdAt: number;
}

export interface LlmWallet {
  network: string;
  wallet: string;
  balance: number;
  asked: number;
  /** Unix seconds the ask can be taken from; 0 without one. */
  notBefore: number;
  /** The balance less what is used and not yet settled. */
  available: string;
  runwaySecs: number | null;
  /** The runway is under a day. */
  low: boolean;
}

export interface LlmLending {
  paid: string;
  owed: string;
  model: string | null;
  group: string | null;
  lentMib: number | null;
}

export interface MarketLlmModelsInput {
  network?: string | null;
}

export interface ChatAnswer {
  content: string;
  finishReason: string;
  tokensIn: number;
  tokensOut: number;
  /** What this answer cost, millionths of a base unit. */
  costE6: string;
  /** The meter's total so far, millionths of a base unit. */
  billedE6: string;
}

export interface MarketLlmChatInput {
  meter: string;
  messages: ChatMessageInput[];
  maxTokens?: number | null;
  temperature?: number | null;
  topP?: number | null;
  /** Texts that end the answer. */
  stop?: string[] | null;
}

export interface ChatMessageInput {
  role: string;
  content: string;
}

export interface TapQuote {
  meter: string;
  model: string;
  network: string;
  chain: TapQuoteChain;
  feeBps: number;
  spendPerHour: string;
  /** One per lending box: `key` is the 32-byte id the wallet opens it under, `seller` the box's payout address, `rate` base units an hour. */
  taps: TapQuoteTap[];
  /** Unix seconds: the taps must be open by then. */
  openBefore: number;
}

export interface TapQuoteChain {
  network: string;
  name: string;
  family: string;
  chain_id: number | null;
  usdc: string;
  pay: string | null;
  treasury: string;
}

export interface TapQuoteTap {
  id: string;
  key: string;
  seller: string;
  rate: string;
}

export interface MarketTapQuoteInput {
  model: string;
  network?: string | null;
  spendPerHour: string;
}

export interface MarketTapConfirm {
  meter: string;
  state: string;
}

export interface MarketTapConfirmInput {
  meter: string;
  wallet: string;
}

export interface MarketTapStop {
  meter: string;
  state: string;
}

export interface MarketTapStopInput {
  meter: string;
  wallet?: string | null;
}
