/* A selection of a diagram as text for the box's AI: the words of its cards,
 * the groups they stand in and the arrows between them. A drawing says most
 * of what it means with its arrows, and a model reads only words. */

import type { ArrowEdge, CardNode, Picked, Snap } from "../core";
import { inside } from "./inside";

const said = (text: string | undefined): string => (text ?? "").trim();

function words(card: CardNode): string {
  return [card.label, card.text, card.url, card.file].map(said).filter((text) => text !== "").join("\n");
}

/** What an arrow calls a card: its first line, without Markdown's marks. */
function name(card: CardNode): string {
  const line = words(card).split("\n").find((text) => text.trim() !== "") ?? "";
  return line.replace(/^[#>\-*\s]+/, "").replace(/[*_`]+/g, "").trim().slice(0, 80);
}

/** The cards picked, what lies in a picked group, and the ends of a picked arrow. */
function shown(snap: Snap, picked: Picked): CardNode[] {
  const groups = snap.nodes.filter((card) => card.type === "group" && picked.nodes.includes(card.id));
  const ends = snap.edges.filter((edge) => picked.edges.includes(edge.id)).flatMap((edge) => [edge.fromNode, edge.toNode]);
  return snap.nodes
    .filter((card) => picked.nodes.includes(card.id) || ends.includes(card.id) || groups.some((group) => inside(card, group)))
    .sort((one, other) => one.y - other.y || one.x - other.x);
}

/** The smallest of `groups` that `card` lies in. */
function groupOf(card: CardNode, groups: readonly CardNode[]): CardNode | undefined {
  return groups
    .filter((group) => group.id !== card.id && inside(card, group))
    .sort((one, other) => one.width * one.height - other.width * other.height)[0];
}

function arrow(edge: ArrowEdge, from: string, to: string): string {
  const back = edge.fromEnd === "arrow";
  const forth = edge.toEnd !== "none";
  const label = said(edge.label).replace(/\s+/g, " ");
  const line = back && forth ? `${from} <-> ${to}` : back ? `${to} -> ${from}` : forth ? `${from} -> ${to}` : `${from} -- ${to}`;
  return label === "" ? `- ${line}` : `- ${line} (${label})`;
}

/** Empty when the selection has no words at all. */
export function selectionWords(snap: Snap, picked: Picked): string {
  const cards = shown(snap, picked);
  const groups = cards.filter((card) => card.type === "group");
  const inGroup = (group: CardNode | undefined) => cards.filter((card) => card.type !== "group" && words(card) !== "" && groupOf(card, groups) === group);
  const parts = inGroup(undefined).map(words);
  for (const group of groups) {
    const held = inGroup(group).map((card) => `- ${words(card)}`);
    const title = said(group.label);
    if (title === "" && held.length === 0) continue;
    parts.push([`Cards in the group "${title}":`, ...held].join("\n"));
  }
  if (parts.length === 0) return "";
  const names = new Map(cards.map((card) => [card.id, name(card)]));
  const arrows = snap.edges.flatMap((edge) => {
    const [from, to] = [names.get(edge.fromNode) ?? "", names.get(edge.toNode) ?? ""];
    return from === "" || to === "" ? [] : [arrow(edge, from, to)];
  });
  if (arrows.length > 0) parts.push(["Arrows:", ...arrows].join("\n"));
  return parts.join("\n\n");
}
