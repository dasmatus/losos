/* The arrows of a diagram as sentences. The box's small model reads
 * `"A" points to "C".` right far more often than a list of `A -> C`. */

import type { ArrowEdge } from "../core";
import { directionOf } from "./directions";

/** What one card points to; `label` is written on the arrow. */
interface Way { from: string; to: string; label: string }

const listed = (words: readonly string[]): string => (words.length < 2 ? words.join("") : `${words.slice(0, -1).join(", ")} and ${words.at(-1)}`);
const quoted = (names: readonly string[]): string => listed(names.map((name) => `"${name}"`));

/** One sentence for each card: when two cards shared one, the model often
 * left the second out. */
function pointing(ways: readonly Way[], order: readonly string[]): string[] {
  return order.flatMap((from) => {
    const targets = new Set(ways.filter((way) => way.from === from).map((way) => `"${way.to}"${way.label}`));
    return targets.size === 0 ? [] : [`"${from}" points to ${listed([...targets])}.`];
  });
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
