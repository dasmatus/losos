/* Made by scripts/graph.ts from backend/graphql/pins.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Pins, PinsSetInput } from "./pins-types";

/** What the owner pinned to the sidebar. */
export function pins<T = Pins>(options: AskOptions = {}): Promise<T> {
  return box.ask("pins", "query pins { pins { pins { kind app release install id path folder owner name key } limit } }", {}, options);
}

/** Replace the sidebar's pins. */
export function pinsSet<T = Pins>(given: { input: PinsSetInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("pinsSet", "mutation pinsSet($input: PinsSetInput!) { pinsSet(input: $input) { pins { kind app release install id path folder owner name key } limit } }", given, options);
}
