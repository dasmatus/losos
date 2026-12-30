/* What a box answers LosOS Wiki and a person's profile page, for the test
 * that walks through them on top of answerWalk (walk-box.ts), each answer
 * as late. */
import type { Page } from 'playwright';

const when = { sha: 'c'.repeat(40), date: '2026-10-21T09:00:00Z', author: 'Matus', subject: 'Update Home' };

const space = (repo: string) => ({
  owner: 'notshared', repo, full_name: `notshared/${repo}`, description: '', visibility: 'internal', writable: true, pages: 2, home: 'Home',
  updated: when, html_url: `/wiki/notshared/${repo}`,
});
const overview = {
  exists: true, writable: true, clone_url: 'https://mattbox.home.arpa/repos/notshared/garden.wiki.git', branch: 'main', home: 'Home', updated: when,
  pages: ['Home', 'Planting'].map((name) => ({ name, title: name, path: `${name}.md`, size: 9 })),
};
const wikiPage = (name: string, text: string) => ({
  name, title: name, path: `${name}.md`, sha: 'a'.repeat(40), commit: 'd'.repeat(40), text, updated: when, history: [when],
  sidebar: null, sidebar_page: null, footer: null, footer_page: null,
});
const hit = {
  owner: 'notshared', repo: 'garden', page: 'Planting', title: 'Planting', line: 1, text: 'Tomatoes after the last frost.', html_url: '/wiki/notshared/garden/Planting',
};

const person = (name: string, displayName: string, body: string) => ({
  name, displayName, pronouns: '', about: '', accent: 'violet', accentChosen: true, picture: null, banner: null, role: 'member',
  page: { accolades: [], words: { title: 'Now growing', body }, showcases: ['words', 'forum'] },
});
const topic = { kind: 'topic', title: 'Who has the ladder?', excerpt: 'It was in the shed.', url: '/forum/t/4', at: 1_765_000_000 };

/* The later of two that match wins, as with page.route. */
const answers: [string, object | ((url: URL) => object)][] = [
  ['**/repos/api/v1/wikis**', (url) => ({ wikis: [space('garden'), space('kitchen')], hits: url.searchParams.get('q') ? [hit] : [] })],
  ['**/repos/api/v1/repos/notshared/*/wiki', overview],
  ['**/repos/api/v1/repos/notshared/garden/wiki/pages/Home', wikiPage('Home', 'Start with the beds.')],
  ['**/repos/api/v1/repos/notshared/garden/wiki/pages/Planting', wikiPage('Planting', 'Tomatoes go in late.')],
  ['**/repos/api/v1/repos/notshared/kitchen/wiki/pages/Home', wikiPage('Home', 'Bean soup and bread.')],
  ['**/kb/api/**', { sites: [{ slug: 'birds', title: 'Bird notes', audience: 'box', notes: 1, updated: 1_760_000_000, mine: false }], hits: [] }],
  ['**/kb/api/birds/site', { slug: 'birds', title: 'Bird notes', audience: 'box', vault: { notes: [{ path: 'Robins.md', title: 'Robins' }] } }],
  ['**/api/profiles/eva', person('eva', 'Eva', 'Beans.')],
  ['**/api/profiles/jana', person('jana', 'Jana', 'Peas.')],
  ['**/api/contacts/suggest**', { contacts: [] }],
  ['**/api/mail/with**', { messages: [] }],
  ['**/api/forum/people/*', [topic]],
];

export async function answerRest(page: Page, late: number): Promise<void> {
  for (const [path, body] of answers) {
    await page.route(path, async (route) => {
      await Bun.sleep(late);
      const json = JSON.stringify(typeof body === 'function' ? body(new URL(route.request().url())) : body);
      // A page left early drops its question.
      await route.fulfill({ status: 200, contentType: 'application/json', body: json }).catch(() => {});
    });
  }
}
