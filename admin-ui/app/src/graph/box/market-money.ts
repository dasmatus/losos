/* Made by scripts/graph.ts from backend/graphql/market-money.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { MarketCoinPayInput, MarketConfirmInput, MarketFeesPay, MarketFeesPayInput, MarketOnrampInput, MarketOnrampStatusInput, OnrampOrder, PostMarketCoinKeyInput, PostMarketPayoutInput, PostMarketRpcInput, Rpc } from "./market-money-types";
import type { CoinPayment } from "./market-orders-types";
import type { MarketAction } from "./market-usdc-types";

/** Sets the payout address, proved by a wallet signature. */
export function marketPayoutSet<T = MarketAction>(given: { input: PostMarketPayoutInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketPayoutSet", "mutation marketPayoutSet($input: PostMarketPayoutInput!) { marketPayoutSet(input: $input) { available stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } } }", given, options);
}

/** Pay this box now for its sales whose slots are over. */
export function marketRelease<T = MarketAction>(options: AskOptions = {}): Promise<T> {
  return box.ask("marketRelease", "mutation marketRelease { marketRelease { available stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } } }", {}, options);
}

/** Count a mined USDC transfer against a market order. */
export function marketConfirm<T = MarketAction>(given: { input: MarketConfirmInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketConfirm", "mutation marketConfirm($input: MarketConfirmInput!) { marketConfirm(input: $input) { available stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } } }", given, options);
}

/** Count a USDC transfer against the platform fees owed on coin sales. */
export function marketFeesPay<T = MarketFeesPay>(given: { input: MarketFeesPayInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketFeesPay", "mutation marketFeesPay($input: MarketFeesPayInput!) { marketFeesPay(input: $input) { available stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } paid credited owed } }", given, options);
}

/** Sets a coin's payout key. */
export function marketCoinKeySet<T = MarketAction>(given: { input: PostMarketCoinKeyInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketCoinKeySet", "mutation marketCoinKeySet($input: PostMarketCoinKeyInput!) { marketCoinKeySet(input: $input) { available stablecoin { order_id order_id_hash gross fee fee_offset pay_before deadline chains { network name family chain_id usdc pay treasury seller buyer_box seller_box } coins } } }", given, options);
}

/** Pay a market order in a coin. */
export function marketCoinPay<T = CoinPayment>(given: { input: MarketCoinPayInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketCoinPay", "mutation marketCoinPay($input: MarketCoinPayInput!) { marketCoinPay(input: $input) { coin address amount uri pay_before state paid due extra confirmations required txs } }", given, options);
}

/** The wallet's own relay to a chain. */
export function marketRpc<T = Rpc>(given: { input: PostMarketRpcInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketRpc", "mutation marketRpc($input: PostMarketRpcInput!) { marketRpc(input: $input) { result error { code message data } } }", given, options);
}

/** Start a Binance order for USDC on Base to this box's wallet. */
export function marketOnramp<T = OnrampOrder>(given: { input: MarketOnrampInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketOnramp", "mutation marketOnramp($input: MarketOnrampInput!) { marketOnramp(input: $input) { order_id link link_expires euros address network stage status usdc tx } }", given, options);
}

/** Where a Binance order for USDC is. */
export function marketOnrampStatus<T = OnrampOrder>(given: { input: MarketOnrampStatusInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("marketOnrampStatus", "mutation marketOnrampStatus($input: MarketOnrampStatusInput!) { marketOnrampStatus(input: $input) { order_id link link_expires euros address network stage status usdc tx } }", given, options);
}
