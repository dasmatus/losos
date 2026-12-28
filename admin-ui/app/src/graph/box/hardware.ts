/* Made by scripts/graph.ts from backend/graphql/hardware.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { LabCatalogue, LabOrder, LabOrderInput, LabOrderPaid, LabOrderPayInput } from "./hardware-types";

/** Whether hardware can be ordered from LosOS Diagrams, and the official edge's catalogue. */
export function labOrderCatalogue<T = LabCatalogue>(options: AskOptions = {}): Promise<T> {
  return box.ask("labOrderCatalogue", "query labOrderCatalogue { labOrderCatalogue { enabled available reason catalogue } }", {}, options);
}

/** Order hardware from the official edge's catalogue. */
export function labOrder<T = LabOrder>(given: { input: LabOrderInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("labOrder", "mutation labOrder($input: LabOrderInput!) { labOrder(input: $input) { available order_id amount currency chains { network name family chain_id usdc pay treasury } } }", given, options);
}

/** Count a mined USDC transfer against a hardware order. */
export function labOrderPay<T = LabOrderPaid>(given: { input: LabOrderPayInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("labOrderPay", "mutation labOrderPay($input: LabOrderPayInput!) { labOrderPay(input: $input) { available order_id paid } }", given, options);
}
