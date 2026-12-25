import {translate} from '@docusaurus/Translate';
import type {PaletteRow, RowGroup} from '@/palette/row';
import {FileText, Hash, Search, TextAlignStart} from '@keyline-icons/react';
import type {Chapter} from '../shell/chapters';
import {address, Kind, snippet, type Answer} from './offline';
import type {Answers} from './use-answers';

/* The handbook's answers as the palette's rows. */

export type Row = PaletteRow & {to: string};

type Group = RowGroup<Row>;

function group(id: string, title: string, items: Row[]): Group {
  return {id, title, items, note: null};
}

function pagesTitle(): string {
  return translate({id: 'losos.search.pages', message: 'Pages', description: 'Search popup: the pages found'});
}

/** Before anything is typed: the chapters. */
export function chapterGroups(chapters: Chapter[]): Group[] {
  const rows = chapters.map(({key, label, to, icon}) => ({id: `chapter-${key}`, group: 'pages', title: label, icon, to}));
  return [group('pages', pagesTitle(), rows)];
}

function pageRow(answer: Answer): Row {
  const {document, page} = answer;
  const {t, b} = page || document;
  return {id: `page-${document.i}`, group: 'pages', title: t, detail: b?.join(' › '), icon: FileText, to: address(answer)};
}

function sectionRow(answer: Answer): Row {
  const {document, page} = answer;
  return {id: `section-${document.i}`, group: 'sections', title: document.t, detail: page ? page.t : undefined, icon: Hash, to: address(answer)};
}

function textRow(answer: Answer): Row {
  const {document, page} = answer;
  const on = page ? page.t : undefined;
  const title = document.s || on || document.t;
  const location = on === title ? undefined : on;
  return {id: `text-${document.i}`, group: 'text', title, location, snippet: snippet(answer), icon: TextAlignStart, to: address(answer)};
}

/** Many pages open with their own description: that text once, not twice. */
function distinct(answers: Answer[]): Answer[] {
  const texts = answers.filter(({type}) => type === Kind.Content).map(({document}) => document);
  return answers.filter(({type, document: {u, t}}) => type !== Kind.Description || !texts.some((text) => text.u === u && text.t.startsWith(t)));
}

function every(query: string, searchPage: string): Group {
  const title = translate({id: 'losos.search.more', message: 'More', description: 'Search popup: above the link to the search page'});
  const label = translate({id: 'theme.SearchBar.seeAll', message: 'See all results'});
  const to = `${searchPage}?${new URLSearchParams({q: query.trim()})}`;
  return group('more', title, [{id: 'every', group: 'more', title: label, icon: Search, to}]);
}

/** A line in place of rows, while the index loads or when it cannot. */
function noted({state}: Answers): Group[] {
  if (state === 'ready') return [];
  const text =
    state === 'failed'
      ? translate({id: 'losos.search.failed', message: 'The search did not load. Reload the page to try again.', description: 'Search popup: the index could not be fetched'})
      : translate({id: 'losos.search.looking', message: 'Looking through the handbook', description: 'Search popup: before the first answers'});
  return [{...group('pages', pagesTitle(), []), note: {text, busy: state !== 'failed'}}];
}

export function answerGroups(answers: Answers, query: string, searchPage: string): Group[] {
  const {items} = answers;
  if (items.length === 0) return noted(answers);
  const of = (...kinds: Kind[]): Answer[] => items.filter(({type}) => kinds.includes(type));
  const sections = translate({id: 'losos.search.sections', message: 'Sections', description: 'Search popup: the headings found'});
  const text = translate({id: 'losos.search.text', message: 'Text on the pages', description: 'Search popup: the paragraphs found'});
  return [
    group('pages', pagesTitle(), of(Kind.Title, Kind.Keywords).map(pageRow)),
    group('sections', sections, of(Kind.Heading).map(sectionRow)),
    group('text', text, distinct(of(Kind.Description, Kind.Content)).map(textRow)),
    every(query, searchPage),
  ].filter(({items: rows}) => rows.length > 0);
}
