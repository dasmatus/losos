/* Made by scripts/graph.ts from backend/graphql/machines.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { VmImageRemoveInput, VmListingCloseInput, VmListingCreateInput, VmOrderInput, Vms } from "./machines-types";
import type { MarketAction } from "./market-usdc-types";

/** Virtual machines on the mesh: the catalogue, listings, this box's account and its machines. */
export function vms<T = Vms>(options: AskOptions = {}): Promise<T> {
  return box.ask("vms", "query vms { vms { available reason catalogue { images { id name family cloud_init efi disk_gib memory_mib } installer_only not_offered { family why } shape { cpu memory_mib disk_gib } fee_bps max_replicas max_upload_bytes published } listings { id kind unit unit_price currency available } account { fee_bps currency seller_ready can_sell_storage can_sell_compute can_host_vms vm_fee_bps uploads { id name stored size min_disk_gib created_at } listings { id kind unit unit_price capacity available active locked_until } entitlements { storage_gib compute_vcpu_hours next_expiry } purchases { id kind unit quantity amount fee fee_offset seller_net currency status created_at paid_at expires_at expired volume vm { image name address created halted } tx network coin { coin address amount uri pay_before state paid due extra confirmations required txs } escrow { network deposit step reason refund } payout_at } sales { id kind unit quantity amount fee fee_offset seller_net currency status created_at paid_at expires_at expired volume vm { image name address created halted } tx network coin { coin address amount uri pay_before state paid due extra confirmations required txs } escrow { network deposit step reason refund } payout_at } payouts { held ready paying next_at auto_after_secs } direct_pay offline_refund_secs payout payout_solana usdc { test chain_id solana chains { network name family chain_id usdc pay treasury } ens_chain_id prices { eth sol } onramp } coins coin_keys { btc xmr zec } coin_fees_owed coin_fees_since coin_fee_credit coin_fee_limit coin_fee_grace_secs coin_sales_paused } machines { order_id replicas { name status } } } }", {}, options);
}

/** Order machine replicas from a listing. */
export function vmOrder<T = MarketAction>(given: { input: VmOrderInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("vmOrder", "mutation vmOrder($input: VmOrderInput!) { vmOrder(input: $input) { available stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } } }", given, options);
}

/** Offer replicas of machines on this box, priced per replica-month. */
export function vmListingCreate<T = MarketAction>(given: { input: VmListingCreateInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("vmListingCreate", "mutation vmListingCreate($input: VmListingCreateInput!) { vmListingCreate(input: $input) { available stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } } }", given, options);
}

/** Stop offering machines; running ones keep their month. */
export function vmListingClose<T = MarketAction>(given: { input: VmListingCloseInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("vmListingClose", "mutation vmListingClose($input: VmListingCloseInput!) { vmListingClose(input: $input) { available stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } } }", given, options);
}

/** Remove an uploaded machine image. */
export function vmImageRemove<T = MarketAction>(given: { input: VmImageRemoveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("vmImageRemove", "mutation vmImageRemove($input: VmImageRemoveInput!) { vmImageRemove(input: $input) { available stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } } }", given, options);
}
