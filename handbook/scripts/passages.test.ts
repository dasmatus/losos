import {expect, test} from 'bun:test';
import {pagesIn} from './passages';
import {parts, sectionsOf} from './passages/markdown';

test('a page is cut at its headings, with the ids the site gives them', () => {
  const page = [
    '---',
    'title: Backup',
    '---',
    "import Tabs from '@theme/Tabs';",
    'Copies [your files](./files.md) **every** night.',
    '## Restore it {#restoring}',
    ':::note[Before you start]',
    'Type `losos restore <name>`.<br/>',
    ':::',
    '## Čo ďalej?',
    '```sh',
    '# not a heading',
    '```',
    '## Čo ďalej?',
    '| A | B |',
    '| --- | --- |',
    '| 1 | 2 |',
    '## Empty',
  ].join('\n');
  expect(sectionsOf(page)).toEqual([
    {heading: '', id: '', text: 'Copies your files every night.'},
    {heading: 'Restore it', id: 'restoring', text: 'Before you start\nType `losos restore <name>`.'},
    {heading: 'Čo ďalej?', id: 'čo-ďalej', text: '```sh\n# not a heading\n```'},
    {heading: 'Čo ďalej?', id: 'čo-ďalej-1', text: '| A | B |\n| 1 | 2 |'},
  ]);
});

test('no tag is left by taking another one out', () => {
  const [one] = sectionsOf('A <scr<b>ipt>bold</b> <!<!-- x -->-- y -->word, `<b>` stays.');
  expect(one!.text).toBe('A bold word, `<b>` stays.');
});

test('a long text is cut between paragraphs first', () => {
  const [one, two] = ['one '.repeat(20).trim(), 'two '.repeat(20).trim()];
  expect(parts(`${one}\n\n${two}`, 100)).toEqual([one, two]);
  expect(parts('a'.repeat(25), 10)).toEqual(['a'.repeat(10), 'a'.repeat(10), 'a'.repeat(5)]);
});

test('every language has the same pages, in short passages', async () => {
  const [en, sk, de] = await Promise.all(['en', 'sk', 'de'].map(pagesIn));
  const paths = en!.map((page) => page.path);
  expect(paths).toContain('manual/backup-and-erase/');
  expect(sk!.map((page) => page.path)).toEqual(paths.map((path) => `sk/${path}`));
  expect(de!.map((page) => page.path)).toEqual(paths.map((path) => `de/${path}`));
  for (const page of [...en!, ...sk!, ...de!]) {
    expect(page.title).not.toEndWith('.md');
    for (const {text} of page.passages) expect(text.length).toBeLessThanOrEqual(700);
  }
});
