/* The Store's lists as the box answers them, small, for the browser checks
 * that stub /api/store/*. */

import type { StoreInstalled, StoreItem } from '../src/store/types.ts';

const addOn = (name: string, summary: string): StoreItem => ({
  id: `mcp-${name}`,
  kind: 'mcp',
  name,
  summary,
  source: 'modelcontextprotocol/servers',
  publisher: 'Model Context Protocol',
  verified: true,
  category: 'development',
  installRef: `npm:@modelcontextprotocol/server-${name}`,
});

export const service = (name: string, category: string, summary: string, author: string): StoreItem => {
  const slug = name.toLowerCase().replaceAll(' ', '-');
  return {
    id: `service-${slug}`,
    kind: 'service',
    name,
    summary,
    source: 'awesome-selfhosted',
    publisher: slug,
    author,
    authorUrl: `https://github.com/${author}`,
    category,
    installRef: `${slug}/${slug}:latest`,
  };
};

const skill = (source: string, name: string, summary: string): StoreItem => ({
  id: `skill-${source}-${name}`,
  kind: 'skill',
  name,
  summary,
  source,
  publisher: source.split('/')[0] ?? source,
  category: 'engineering',
  installRef: `git+https://github.com/${source}.git#skills/${name}`,
});

const template = (slug: string, category: string, name: string, country: string): StoreItem => ({
  id: `template:losos:${slug}`,
  kind: 'template',
  name,
  summary: `${name}, ready to fill in.`,
  source: 'LosOS',
  publisher: country,
  verified: true,
  category,
  installRef: `losos:${slug}`,
});

export const storeItems = (): StoreItem[] => [
  addOn('filesystem', 'Read and write files under a folder you choose.'),
  addOn('github', 'Search repositories, read issues and open pull requests.'),
  addOn('memory', 'A small knowledge graph the assistant keeps between sessions.'),
  service('Jellyfin', 'media', 'Stream your own movies and music.', 'jellyfin'),
  service('DocuSeal', 'files', 'Fill in and sign documents.', 'docusealco'),
  service('Home Assistant', 'automation', 'Automate lights, sensors and appliances at home.', 'home-assistant'),
  skill('backnotprop/pstack', 'code-review', 'Review a change and say what to fix first.'),
  skill('mattpocock/skills', 'typescript-errors', 'Explain and fix a TypeScript error.'),
  skill('anthropics/skills', 'brand-guidelines', 'Keep writing and colours on brand.'),
  template('din-5008-a', 'letters', 'Letter, DIN 5008 form A', 'Deutschland'),
  template('apa-7', 'academic', 'Paper, APA 7', 'International'),
  template('invoice-sk', 'company', 'Invoice', 'Slovensko'),
];

/** What the box has from the Store before a check starts. */
export const storeInstalled = (): StoreInstalled[] =>
  storeItems()
    .filter((item) => item.id === 'mcp-filesystem' || item.id === 'service-jellyfin')
    .map((item, at) => ({
      id: `installed-${at + 1}`,
      itemId: item.id,
      kind: item.kind,
      name: item.name,
      source: item.source,
      publisher: item.publisher,
      installRef: item.installRef,
      ...(item.kind === 'mcp' ? { target: 'assistant' as const, assistantSlug: 'loso' } : { target: 'box' as const }),
      installedAt: '2026-01-04T10:15:00.000Z',
    }));
