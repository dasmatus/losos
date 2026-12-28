/* Made by scripts/graph.ts from backend/graphql/market.graphql: change that. */

import type { StablecoinInvoice } from "./market-usdc-types";

export interface MarketAction {
  available: boolean;
}

export interface MarketListed {
  available: boolean;
  /** What marketListingClose and vmListingClose take. */
  listing_id: string;
}

export interface MarketCheckout {
  available: boolean;
  /** test or live. */
  mode: string | null;
  order_id: string;
  amount: number;
  fee: number;
  currency: string;
  /** The USDC invoice the owner's wallet pays. */
  stablecoin: StablecoinInvoice;
}

export interface MarketReleased {
  available: boolean;
  /** Minor units, for slots still running. */
  held: number;
  /** Minor units, from slots that are over. */
  ready: number;
  /** Minor units on their way to this box. */
  paying: number;
  /** Unix seconds: when the next running slot ends. */
  next_at: number | null;
  auto_after_secs: number;
}
