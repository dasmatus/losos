/* Made by scripts/graph.ts from backend/graphql/hive.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Hive, HiveStorage, PairHive, PairHiveInput, ShowHiveCode } from "./hive-types";

/** The boxes of hivemind and which of them stands in for this one. */
export function hiveStatus<T = Hive>(options: AskOptions = {}): Promise<T> {
  return box.ask("hiveStatus", "query hiveStatus { hiveStatus { on standby key peers { name url key moved } pool { name key } } }", {}, options);
}

/** The storage the boxes have together: what each box adds, how much more fits, and every volume with its copies. */
export function hiveStorage<T = HiveStorage>(options: AskOptions = {}): Promise<T> {
  return box.ask("hiveStorage", "query hiveStorage { hiveStorage { on state thisBox total free used copies room boxes { name on shares free used pooled } volumes { name account size boxes current mountedOn state } } }", {}, options);
}

/** Shows a pairing code for another box to type. */
export function hiveCodeShow<T = ShowHiveCode>(options: AskOptions = {}): Promise<T> {
  return box.ask("hiveCodeShow", "mutation hiveCodeShow { hiveCodeShow { code } }", {}, options);
}

/** Pairs this box with another one by its code. */
export function hivePair<T = PairHive>(given: { input: PairHiveInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("hivePair", "mutation hivePair($input: PairHiveInput!) { hivePair(input: $input) { name } }", given, options);
}
