/* Made by scripts/graph.ts from edge/graph/graphql-manage/gateway.graphql: change that. */

import { manage, type AskOptions } from "../manage";
import type { BoxForgotten, Gateway, UplinkChanged, UplinkInput } from "./gateway-types";

/** The edge gateway's own settings. */
export function gateway<T = Gateway>(options: AskOptions = {}): Promise<T> {
  return manage.ask("gateway", "query gateway { gateway { name passport { edgeKey claimed owner { fingerprint userId } } uplink { set { id registrarUrl tunnelEndpoint } relaying } enrolled cluster { joined { name member secret url gateways { member url } } } main { site gateway cluster boxes tier } edge { measured { heartbeat_ttl_secs reconcile_interval_secs market { fee_bps coin_fee_limit_bps offline_refund_after_secs currency direct_pay } } defaults { heartbeat_ttl_secs reconcile_interval_secs market { fee_bps coin_fee_limit_bps offline_refund_after_secs currency direct_pay } } } } }", {}, options);
}

/** Relay the boxes here through a hub. */
export function uplinkSet<T = UplinkChanged>(given: { input: UplinkInput }, options: AskOptions = {}): Promise<T> {
  return manage.ask("uplinkSet", "mutation uplinkSet($input: UplinkInput!) { uplinkSet(input: $input) { set } }", given, options);
}

/** Stop relaying. */
export function uplinkClear<T = UplinkChanged>(options: AskOptions = {}): Promise<T> {
  return manage.ask("uplinkClear", "mutation uplinkClear { uplinkClear { set } }", {}, options);
}

/** Forget a box that left. It enrols again on its next contact. */
export function boxForget<T = BoxForgotten>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return manage.ask("boxForget", "mutation boxForget($id: String!) { boxForget(id: $id) { forgotten } }", given, options);
}
