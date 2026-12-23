/* LosOS Repos's issues and boards in LosOS Office's documents, checked
 * without a browser: a `<Board>`'s props become the tracker's filter and
 * the picker's choice becomes props again; `<Issue>` and `<Board>` read
 * into the editor's nodes and write back as the same self-closing
 * elements; losos-mdx draws them, with no script, as links to the same
 * places the editor's code names.
 *
 *   bun tests/office-embeds.unit.ts     (needs src/mdx/pkg: bun run mdx)
 */

import assert from './assert.ts';

Bun.plugin({
  name: 'wasm-url',
  setup(build) {
    build.onLoad({ filter: /\.wasm\?url$/ }, () => ({ contents: 'export default ""', loader: 'js' }));
  },
});

const wasm = await import(new URL('../src/mdx/pkg/losos_mdx.js', import.meta.url).href);
wasm.initSync({ module: await Bun.file(new URL('../src/mdx/pkg/losos_mdx_bg.wasm', import.meta.url)).arrayBuffer() });

const { parseMdx, renderMdx } = await import('../src/mdx/wasm.ts');
const { fromMdast } = await import('../src/mdx/from-mdast.ts');
const { toMdx } = await import('../src/mdx/to-mdx.ts');
const { schema } = await import('../src/mdx/schema.ts');
const embed = await import('../src/mdx/tracker-embed.ts');

const read = (text: string) => fromMdast(parseMdx(text, 'mdx').tree, text);
const fresh = (doc: { toJSON(): unknown }) => schema.nodeFromJSON(doc.toJSON());

let failed = 0;
const check = (name: string, fn: () => void) => {
  try {
    fn();
    console.log(`ok   ${name}`);
  } catch (e) {
    failed++;
    console.log(`FAIL ${name}\n${(e as Error).stack ?? e}`);
  }
};

check('a board\'s props become the tracker\'s filter', () => {
  assert.deepEqual(embed.boardFilter({ project: 'los, web', state: 'open', assignee: 'me', label: 'bug,ui', q: ' tent ' }), {
    limit: 50,
    project: ['LOS', 'WEB'],
    category: ['active'],
    assignee: ['me'],
    label: ['bug', 'ui'],
    q: 'tent',
  });
  assert.deepEqual(embed.boardFilter({ state: 'closed,done', limit: '7' }), { limit: 7, category: ['done', 'canceled'] });
});

check('words and keys a board does not know are left out, never sent', () => {
  assert.deepEqual(embed.boardFilter({ project: 'x,../a,LOS', state: 'sideways', limit: '0' }), { limit: 50, project: ['LOS'] });
  assert.deepEqual(embed.boardFilter({}), { limit: 50 });
});

check('the picker\'s choice is written as props and read back', () => {
  const choice = { projects: ['los'], states: ['open'], assignees: ['me'], labels: ['bug'], q: '', layout: 'board' as const, title: ' Mine ' };
  const props = embed.boardProps(choice);
  assert.deepEqual(props, { project: 'LOS', state: 'open', assignee: 'me', label: 'bug', q: '', layout: 'board', title: 'Mine', limit: '' });
  assert.deepEqual(embed.boardChoice(props), { ...choice, projects: ['LOS'], title: 'Mine' });
  assert.equal(embed.boardProps({ ...choice, layout: 'list' }).layout, '');
});

check('an issue key is checked and written as the tracker writes it', () => {
  assert.equal(embed.issueKey(' los-12 '), 'LOS-12');
  for (const bad of ['LOS', 'L-1', 'LOS-0', 'LOS-1x', '../x-1', 'LOS-1"']) assert.equal(embed.issueKey(bad), null, bad);
});

check('the board\'s link is the one losos-mdx writes', () => {
  const props = { project: 'LOS', state: 'open', assignee: 'me', label: 'bug', layout: 'board' };
  assert.equal(embed.boardHref(props), '/repos/issues/p/LOS?category=active&assignee=me&label=bug&layout=board');
  const html = renderMdx('<Board project="LOS" state="open" assignee="me" label="bug" layout="board" />\n', 'mdx').html;
  assert.ok(html.includes('href="/repos/issues/p/LOS?category=active&amp;assignee=me&amp;label=bug&amp;layout=board"'), html);
  assert.equal(embed.boardHref({ project: 'LOS,WEB' }), '/repos/issues/all?project=LOS,WEB');
});

check('<Issue> and <Board> read into nodes and write back as written', () => {
  const text = 'Waiting on <Issue id="LOS-12" /> first.\n\n<Board project="LOS" state="open" assignee="me" label="bug" layout="board" title="Mine" />\n';
  const doc = read(text);
  const kinds: string[] = [];
  doc.descendants((n) => {
    kinds.push(n.type.name);
  });
  assert.ok(kinds.includes('issue') && kinds.includes('board'), kinds.join(' '));
  assert.equal(toMdx(doc), text);
  assert.equal(toMdx(fresh(doc)), text);
});

check('a board made in the editor writes only the props it has', () => {
  const board = schema.nodes['board']!.create(embed.boardProps({ projects: ['LOS'], states: [], assignees: [], labels: ['bug'], q: '', layout: 'list', title: '' }));
  const issue = schema.nodes['issue']!.create({ id: 'LOS-3' });
  const doc = schema.nodes['doc']!.create(null, [schema.nodes['paragraph']!.create(null, [issue]), board]);
  assert.equal(toMdx(doc), '<Issue id="LOS-3" />\n\n<Board project="LOS" label="bug" />\n');
});

check('a board with children or a prop it does not take stays as written', () => {
  const text = '<Board project="LOS" colour="red" />\n';
  const doc = read(text);
  assert.equal(doc.firstChild?.type.name, 'raw');
  assert.equal(toMdx(doc), text);
});

if (failed > 0) throw new Error(`${failed} failed`);
console.log('office embeds: all passed');
