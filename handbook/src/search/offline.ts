import {fetchIndexesByWorker, searchByWorker} from '@easyops-cn/docusaurus-search-local/dist/client/client/theme/searchByWorker';
import {getStemmedPositions} from '@easyops-cn/docusaurus-search-local/dist/client/client/utils/getStemmedPositions';
import {highlightStemmed} from '@easyops-cn/docusaurus-search-local/dist/client/client/utils/highlightStemmed';

/* The offline index the build makes (@easyops-cn/docusaurus-search-local),
 * asked in its own worker. The package only offers its search as a finished
 * box, so this reads the modules under that box; its version is pinned by
 * bun.lock, and a move of these files fails the build. */

/** Which part of a page an answer matched, as the index numbers them. */
export enum Kind {
  Title = 0,
  Heading = 1,
  Description = 2,
  Keywords = 3,
  Content = 4,
}

type Document = {
  i: number;
  /** The text that was searched: a title, a heading, a paragraph. */
  t: string;
  /** The page's address, and where on it. */
  u: string;
  h?: string;
  /** The section or page the text stands in. */
  s?: string;
  /** A page's chapter, outermost first. */
  b?: string[];
};

export type Answer = {
  document: Document;
  type: Kind;
  /** The page the text is on; `false` when the answer is a page itself. */
  page?: Document | false;
  metadata: Record<string, unknown>;
  tokens: string[];
};

export enum Limit {
  Answers = 12,
  SnippetLetters = 70,
}

/** Fetches the index of this language ahead of the first letter. */
export function prepare(baseUrl: string): Promise<void> {
  return fetchIndexesByWorker(baseUrl, '');
}

export function ask(baseUrl: string, query: string): Promise<Answer[]> {
  return searchByWorker(baseUrl, '', query, Limit.Answers);
}

function plain(html: string): string {
  return html
    .replaceAll('&lt;', '<')
    .replaceAll('&gt;', '>')
    .replaceAll('&quot;', '"')
    .replaceAll('&#039;', "'")
    .replaceAll('&amp;', '&');
}

/** The text around a match, as alternating plain and matched runs. The
 * package marks the matches in escaped HTML, which never nests. */
export function snippet({document, metadata, tokens}: Answer): string[] {
  const html: string = highlightStemmed(document.t, getStemmedPositions(metadata, 't'), tokens, Limit.SnippetLetters);
  return html.split(/<\/?mark>/).map(plain);
}

/** Where an answer opens. The words go along for the page to mark. */
export function address({document, tokens}: Answer): string {
  const words = new URLSearchParams(tokens.map((token) => ['_highlight', token]));
  return `${document.u}${tokens.length > 0 ? `?${words}` : ''}${document.h ?? ''}`;
}
