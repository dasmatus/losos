/* The arrows of a diagram as sentences. The box's small model reads
 * `"A" and "B" point to "C".` right far more often than a list of `A -> C`. */

import type { ArrowEdge } from "../core";
import { directionOf } from "./directions";

/** What one card points to; `label` is written on the arrow. */
interface Way { from: string; to: string; label: string }

const listed = (words: readonly string[]): string => (words.length < 2 ? words.join("") : `${words.slice(0, -1).join(", ")} and ${words.at(-1)}`);
const quoted = (names: readonly string[]): string => listed(names.map((name) => `"${name}"`));

/** Cards that point to the same ones share a sentence. */
function pointing(ways: readonly Way[], order: readonly string[]): string[] {
  const shared = new Map<string, string[]>();
  for (const from of order) {
    const targets = ways.filter((way) => way.from === from).map((way) => `"${way.to}"${way.label}`);
    if (targets.length === 0) continue;
    const said = listed([...new Set(targets)]);
    shared.set(said, [...(shared.get(said) ?? []), from]);
  }
  return [...shared].map(([targets, from]) => `${quoted(from)} ${from.length > 1 ? "point" : "points"} to ${targets}.`);
}

/** `names` holds the name of every card, in the order they are read. */
export function arrowSentences(edges: readonly ArrowEdge[], names: ReadonlyMap<string, string>): string[] {
  const ways: Way[] = [];
  const rest: string[] = [];
  for (const edge of edges) {
    const [from, to] = [names.get(edge.fromNode) ?? "", names.get(edge.toNode) ?? ""];
    const text = (edge.label ?? "").trim().replace(/\s+/g, " ");
    const label = text === "" ? "" : ` (${text})`;
    const way = directionOf(edge);
    if (way === "both") rest.push(`${quoted([from, to])} point to each other${label}.`);
    else if (way === "from") ways.push({ from: to, to: from, label });
    else if (way === "to") ways.push({ from, to, label });
    else rest.push(`A line joins ${quoted([from, to])}${label}.`);
  }
  return [...pointing(ways, [...new Set(names.values())]), ...rest];
}
