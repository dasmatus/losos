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

// Picking the group is enough: what it holds and the arrows come along.
assert.equal(
  selectionWords(drawing, { nodes: ['frame'], edges: [] }),
  [
    'Cards in the group "How it works":',
    '- LosOS cache',
    '- ## **KV cache** on Render\nholds pieces',
    '- Paths on Neon',
    '',
    'Arrows:',
    '- LosOS cache -> KV cache on Render (asks first)',
    '- KV cache on Render -> Paths on Neon',
  ].join('\n'),
);

// Cards alone, without a group: their words, and no arrow to a card not picked.
assert.equal(selectionWords(drawing, { nodes: ['LosOS cache', 'Outside'], edges: [] }), 'Outside\n\nLosOS cache');

// An arrow alone brings the two cards it joins.
assert.ok(selectionWords(drawing, { nodes: [], edges: ['kv-Outside'] }).endsWith('Arrows:\n- KV cache on Render -> Outside'));

// The heads say which way it goes.
const heads = (more: Partial<ArrowEdge>) => selectionWords(snap([card('a', 0, 0), card('b', 0, 90)], [edge('a', 'b', more)]), { nodes: ['a', 'b'], edges: [] }).split('\n').at(-1);
assert.equal(heads({ fromEnd: 'arrow' }), '- a <-> b');
assert.equal(heads({ fromEnd: 'arrow', toEnd: 'none' }), '- b -> a');
assert.equal(heads({ toEnd: 'none' }), '- a -- b');

// Nothing written, nothing to ask about.
assert.equal(selectionWords(snap([card('a', 0, 0, { text: ' ' })], []), { nodes: ['a'], edges: [] }), '');

console.log('ok - a diagram reads as its cards, groups and arrows');
