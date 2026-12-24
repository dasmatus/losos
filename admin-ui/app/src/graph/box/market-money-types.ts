/* Made by scripts/graph.ts from backend/graphql/market-money.graphql: change that. */

export interface PostMarketPayoutInput {
  address: string;
  signature: string;
  family?: string | null;
}

export interface MarketConfirmInput {
  order_id: string;
  tx: string;
  network?: string | null;
}

export interface MarketFeesPay {
  available: boolean;
  paid: number;
  credited: number;
  owed: number;
}

export interface MarketFeesPayInput {
  tx: string;
  network?: string | null;
}

export interface PostMarketCoinKeyInput {
  coin: string;
  key: string;
  /** The private view key; Monero needs it. */
  view_key?: string | null;
}

export interface MarketCoinPayInput {
  order_id: string;
  coin: string;
}

export interface Rpc {
  result: unknown;
  error: RpcError | null;
  jsonrpc: string | null;
  id: unknown;
}

export interface RpcError {
  code: number | null;
  message: string | null;
  data: unknown;
}

export interface PostMarketRpcInput {
  network?: string | null;
  method: string;
  params: unknown[];
}

export interface OnrampOrder {
  order_id: string;
  /** Binance's checkout, on binance.com. */
  link: string;
  /** Unix milliseconds; 0 when Binance gave none. */
  link_expires: number;
  euros: string;
  address: string;
  network: string;
  stage: string;
  /** Binance's own status number. */
  status: number;
  /** USDC bought, as Binance writes it. */
  usdc: string | null;
  /** The withdrawal's transaction on Base. */
  tx: string | null;
}

export interface MarketOnrampInput {
  address: string;
  euros: string;
}

export interface MarketOnrampStatusInput {
  order_id: string;
}

export interface CoinPayment {
  coin: string;
  address: string;
  amount: string;
  /** The payment link with the exact amount (BIP 21 for Bitcoin). */
  uri: string;
  /** Unix seconds. The quote holds until then. */
  pay_before: number;
  state: string;
  paid: string;
  /** What is owed when short: the quote, or the price now when late. */
  due: string | null;
  /** Paid over the quote, for a person to refund. */
  extra: string | null;
  confirmations: number | null;
  required: number;
  txs: string[];
}

export interface MarketEscrow {
  network: string;
  deposit: number;
  step: string;
  reason: string | null;
  /** On a split, what goes back to the buyer, minor units. */
  refund: number | null;
  /** The account that holds a deposit on Solana. */
  account: string | null;
  /** Unix seconds, on Solana: when the buyer can take the deposit back alone. */
  deadline: number | null;
  /** The edge's last release or refund transaction, until it is mined. */
  tx: string | null;
  /** Unix seconds the edge sent it. */
  sent_at: number | null;
  /** The two boxes' escrow keys and the gross, as the chain wrote them. */
  keys: MarketEscrowKeys | null;
  /** The box signature the edge's next call carries. */
  approval: MarketEscrowApproval | null;
}

export interface MarketPayouts {
  /** Held for slots still running. */
  held: number;
  /** From slots that are over: Pay out sends it now. */
  ready: number;
  /** On its way to the seller. */
  paying: number;
  /** Unix seconds: when the next running slot ends. */
  next_at: number | null;
  /** The edge pays out by itself this long after a slot ends. */
  auto_after_secs: number;
}

export interface MarketEscrowKeys {
  buyer_box: string;
  seller_box: string;
  /** USDC base units. */
  gross: number;
}

export interface MarketEscrowApproval {
  /** What goes back to the buyer, USDC base units: 0 is a release. */
  refund: number;
  /** buyer or seller. */
  by: string;
  signature: string;
}
