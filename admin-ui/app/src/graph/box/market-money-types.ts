/* Made by scripts/graph.ts from backend/graphql/market-money.graphql: change that. */

import type { StablecoinInvoice } from "./market-usdc-types";

export interface PostMarketPayoutInput {
  address: string;
  signature: string;
  family: string;
}

export interface MarketConfirmInput {
  order_id: string;
  tx: string;
  network: string;
}

export interface MarketFeesPay {
  available: boolean;
  /** Set on an order: the USDC invoice the owner's wallet pays. */
  stablecoin: StablecoinInvoice | null;
  paid: number;
  credited: number;
  owed: number;
}

export interface MarketFeesPayInput {
  tx: string;
  network: string;
}

export interface PostMarketCoinKeyInput {
  coin: string;
  key: string;
  view_key?: unknown;
}

export interface MarketCoinPayInput {
  order_id: string;
  coin: string;
}

export interface Rpc {
  result: unknown;
  error: RpcError | null;
}

export interface RpcError {
  code: number | null;
  message: string | null;
  data: unknown;
}

export interface PostMarketRpcInput {
  network: string;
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
