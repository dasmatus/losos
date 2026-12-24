/* Made by scripts/graph.ts from backend/graphql/market-orders.graphql: change that. */

import type { CoinAddresses, UsdcPublic } from "./market-usdc-types";

export interface Market {
  available: boolean;
  /** Why, when the owner can see it on the Mesh pane: the edges in reach are none that LosOS runs, so trading is off while sharing works. */
  reason: string | null;
  listings: MarketShelfListing[] | null;
  account: MarketAccount | null;
}

export interface MarketShelfListing {
  id: string;
  kind: string;
  unit: string;
  unit_price: number;
  currency: string;
  available: number;
}

export interface MarketAccount {
  fee_bps: number;
  currency: string;
  /** Buyers can pay this seller: a payout address or coin key is set. */
  seller_ready: boolean;
  can_sell_storage: boolean;
  can_sell_compute: boolean;
  /** Enrolled and hosting machines: what lets this box list them. */
  can_host_vms: boolean | null;
  /** The platform's share of a machine sale, when the edge runs machines. */
  vm_fee_bps: number | null;
  /** This box's own machine images on the edge. */
  uploads: VmUpload[] | null;
  listings: MarketOwnListing[];
  entitlements: MarketAccountEntitlements;
  purchases: MarketOrder[];
  sales: MarketOrder[];
  /** What this box's sales hold for it. */
  payouts: MarketPayouts | null;
  /** The edge also takes payments it cannot hold for the slot (coins, USDC on Solana). Off, it offers only USDC on EVM networks. */
  direct_pay: boolean | null;
  /** A seller's box offline this long in a row during a slot refunds its buyer the share not delivered. */
  offline_refund_secs: number | null;
  /** The seller's USDC address on EVM chains, once they have signed it. */
  payout: string | null;
  /** The seller's USDC owner on Solana, once they have signed it. */
  payout_solana: string | null;
  /** Present when this edge settles the market in USDC. No RPC URL. */
  usdc: UsdcPublic | null;
  /** Coins other than USDC this edge takes for orders. */
  coins: string[] | null;
  /** This box's watch-only keys for them, as the edge's node read them. */
  coin_keys: CoinAddresses | null;
  /** Platform fees owed on this box's coin sales, in the currency's minor unit: the coins went straight to this box's wallet. */
  coin_fees_owed: number | null;
  /** Unix seconds: when this box began to owe them. */
  coin_fees_since: number | null;
  /** A USDC sale that took more than was still owed leaves the rest here; the next coin sale's fee comes out of it first. */
  coin_fee_credit: number | null;
  /** Above this many minor units owed, coin payments stop. Present when the edge takes coins. */
  coin_fee_limit: number | null;
  /** Owed for this long, any amount stops them too. */
  coin_fee_grace_secs: number | null;
  /** Buyers cannot pay this box in a coin until the fees are settled. USDC still works, and each USDC sale pays toward them. */
  coin_sales_paused: boolean | null;
}

export interface VmUpload {
  id: string;
  name: string;
  /** The file is on the edge. False while an upload is under way. */
  stored: boolean;
  size: number | null;
  /** The image's virtual disk size, in GiB rounded up. */
  min_disk_gib: number;
  created_at: number;
}

export interface MarketOwnListing {
  id: string;
  kind: string;
  unit: string;
  unit_price: number;
  capacity: number;
  available: number;
  active: boolean;
  /** Unix seconds. Someone paid for a slot on this listing that runs until then, and it cannot be closed before. */
  locked_until: number | null;
}

export interface MarketAccountEntitlements {
  storage_gib: number;
  compute_vcpu_hours: number;
  next_expiry: number | null;
}

export interface MarketOrder {
  id: string;
  kind: string;
  unit: string;
  quantity: number;
  amount: number;
  fee: number;
  /** On a USDC sale, the part of the fee that paid platform fees owed on earlier coin sales. `seller_net` already leaves it out. */
  fee_offset: number | null;
  seller_net: number;
  currency: string;
  status: string;
  created_at: number;
  paid_at: number | null;
  expires_at: number | null;
  expired: boolean;
  /** `<namespace>/<claim>` once a storage order has its volume. */
  volume: string | null;
  /** A machine order's image, name and address. Absent on other kinds. */
  vm: VmOrderInfo | null;
  /** The transaction that paid a USDC order. */
  tx: string | null;
  /** The network it was paid on; absent on an order from before the edge named networks, which was paid on its first EVM network. */
  network: string | null;
  /** The coin payment, when the buyer chose to pay in a coin. */
  coin: CoinPayment | null;
  /** Where an EVM payment held in the escrow is going. */
  escrow: MarketEscrow | null;
  /** Unix seconds. While the payment is held: when the edge pays the seller by itself, if the seller has not asked sooner. */
  payout_at: number | null;
}

export interface VmOrderInfo {
  /** A catalogue id, or one of this box's upload ids (`upl_…`). */
  image: string;
  name: string;
  /** `https://<order>.<domain>`, when the edge publishes machines. */
  address: string | null;
  /** The replicas exist on the hosting box. */
  created: boolean;
  /** The order lapsed and every replica was stopped. */
  halted: boolean;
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
