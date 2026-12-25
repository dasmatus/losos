/* Made by scripts/graph.ts from backend/graphql/market.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { MarketAction, MarketCheckout, MarketListed } from "./market-types";
import type { Market } from "./market-orders-types";
import type { MarketListingCloseInput, MarketListingCreateInput, MarketOrderInput } from "./market-usdc-types";

/** The market as this box sees it: the shelf and its own account. */
export function market<T = Market>(options: AskOptions = {}): Promise<T> {
  return box.ask("market", "query market { market { available reason listings { id kind unit unit_price currency available mode } account { fee_bps currency seller_ready can_sell_storage can_sell_compute can_host_vms vm_fee_bps uploads { id name stored size min_disk_gib created_at } listings { id kind unit unit_price capacity available active locked_until } entitlements { storage_gib compute_vcpu_hours next_expiry vm_replicas } purchases { id kind unit quantity amount fee fee_offset seller_net currency status created_at paid_at expires_at expired volume vm { image name address created halted } tx network coin { coin address amount uri pay_before state paid due extra confirmations required txs } escrow { network deposit step reason refund account deadline tx sent_at keys { buyer_box seller_box gross } approval { refund by signature } } payout_at listing_id volume_ok } sales { id kind unit quantity amount fee fee_offset seller_net currency status created_at paid_at expires_at expired volume vm { image name address created halted } tx network coin { coin address amount uri pay_before state paid due extra confirmations required txs } escrow { network deposit step reason refund account deadline tx sent_at keys { buyer_box seller_box gross } approval { refund by signature } } payout_at listing_id volume_ok } payouts { held ready paying next_at auto_after_secs } direct_pay offline_refund_secs payout payout_solana usdc { test chain_id solana chains { network name family chain_id usdc pay treasury } ens_chain_id prices { eth sol } onramp } coins coin_keys { btc xmr zec } coin_fees_owed coin_fees_since coin_fee_credit coin_fee_limit coin_fee_grace_secs coin_sales_paused mode } schizo } }", {}, options);
}

/** Sell storage or compute this box already shares on the mesh. */
export function marketListingCreate<T = MarketListed>(given: { input: MarketListingCreateInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketListingCreate", "mutation marketListingCreate($input: MarketListingCreateInput!) { marketListingCreate(input: $input) { available listing_id } }", given, options);
}

/** Stop selling a listing; paid orders keep their units. */
export function marketListingClose<T = MarketAction>(given: { input: MarketListingCloseInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketListingClose", "mutation marketListingClose($input: MarketListingCloseInput!) { marketListingClose(input: $input) { available } }", given, options);
}

/** Buy units of a listing; the answer carries the USDC invoice to pay. */
export function marketOrder<T = MarketCheckout>(given: { input: MarketOrderInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketOrder", "mutation marketOrder($input: MarketOrderInput!) { marketOrder(input: $input) { available mode order_id amount fee currency stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } } }", given, options);
}
