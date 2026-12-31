/* What the box's AI reads of a selection in Diagrams (src/lab/canvas/words.ts):
 * cards under their group's name, and the arrows between them.
 *
 *   bun tests/diagram-words.unit.ts
 */

import assert from './assert.ts';
import { selectionWords } from '../src/lab/canvas/words.ts';
import type { ArrowEdge, CardNode, Snap } from '../src/lab/core.ts';

const card = (id: string, x: number, y: number, more: Partial<CardNode> = {}): CardNode =>
  ({ id, type: 'text', x, y, width: 100, height: 50, text: id, ...more }) as CardNode;
const edge = (fromNode: string, toNode: string, more: Partial<ArrowEdge> = {}): ArrowEdge =>
  ({ id: `${fromNode}-${toNode}`, fromNode, toNode, ...more }) as ArrowEdge;
const snap = (nodes: CardNode[], edges: ArrowEdge[]): Snap => ({ nodes, edges, canUndo: false, canRedo: false, name: '' });

const drawing = snap(
  [
    card('frame', 0, 0, { type: 'group', text: undefined, label: 'How it works', width: 1000, height: 500 }),
    card('Paths on Neon', 600, 300),
    card('LosOS cache', 20, 20),
    card('kv', 300, 20, { text: '## **KV cache** on Render\nholds pieces' }),
    card('Outside', 2000, 0),
  ],
  [edge('LosOS cache', 'kv', { label: 'asks\nfirst' }), edge('kv', 'Paths on Neon'), edge('kv', 'Outside')],
);

// Picking the group is enough: what it holds and the arrows come along. A card
// the arrows name in full is not listed again.
assert.equal(
  selectionWords(drawing, { nodes: ['frame'], edges: [] }),
  [
    'Group: How it works',
    '- ## **KV cache** on Render\nholds pieces',
    '',
    '"LosOS cache" points to "KV cache on Render" (asks first).',
    '"KV cache on Render" points to "Paths on Neon".',
  ].join('\n'),
);

// Cards alone, without a group: their words, and no arrow to a card not picked.
assert.equal(selectionWords(drawing, { nodes: ['LosOS cache', 'Outside'], edges: [] }), 'Outside\n\nLosOS cache');

// An arrow alone brings the two cards it joins.
assert.ok(selectionWords(drawing, { nodes: [], edges: ['kv-Outside'] }).endsWith('\n\n"KV cache on Render" points to "Outside".'));

const three = [card('a', 0, 0), card('b', 0, 90), card('c, d', 0, 180)];
const read = (nodes: CardNode[], edges: ArrowEdge[]) => selectionWords(snap(nodes, edges), { nodes: nodes.map((one) => one.id), edges: [] });

// Cards that point to the same one share a sentence, and so do several targets.
assert.equal(read(three, [edge('b', 'c, d'), edge('a', 'c, d')]), '"a" and "b" point to "c, d".');
assert.equal(read(three, [edge('a', 'b'), edge('a', 'c, d')]), '"a" points to "b" and "c, d".');

// The heads say which way it goes.
const heads = (more: Partial<ArrowEdge>) => read(three.slice(0, 2), [edge('a', 'b', more)]);
assert.equal(heads({ fromEnd: 'arrow' }), '"a" and "b" point to each other.');
assert.equal(heads({ fromEnd: 'arrow', toEnd: 'none' }), '"b" points to "a".');
assert.equal(heads({ toEnd: 'none' }), 'A line joins "a" and "b".');

// Two groups: every card stays under its own.
const frame = (id: string, y: number) => card(id, -10, y, { type: 'group', text: undefined, label: id, width: 200, height: 80 });
assert.equal(read([frame('One', -10), frame('Two', 80), ...three.slice(0, 2)], [edge('a', 'b')]), 'Group: One\n- a\n\nGroup: Two\n- b\n\n"a" points to "b".');

// Nothing written, nothing to ask about.
assert.equal(selectionWords(snap([card('a', 0, 0, { text: ' ' })], []), { nodes: ['a'], edges: [] }), '');

console.log('ok - a diagram reads as its cards, groups and arrows');
