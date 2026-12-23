import cloud from '@site/docs/img/cloud-photos.png';
import cloudDe from '@site/docs/img/cloud-photos-de.png';
import cloudSk from '@site/docs/img/cloud-photos-sk.png';
import diagrams from '@site/docs/img/diagrams.png';
import diagramsDe from '@site/docs/img/diagrams-de.png';
import diagramsSk from '@site/docs/img/diagrams-sk.png';
import mail from '@site/docs/img/mail-inbox.png';
import mailDe from '@site/docs/img/mail-inbox-de.png';
import mailSk from '@site/docs/img/mail-inbox-sk.png';
import notes from '@site/docs/img/notes-open.png';
import notesDe from '@site/docs/img/notes-open-de.png';
import notesSk from '@site/docs/img/notes-open-sk.png';
import repos from '@site/docs/img/git-pull.png';
import reposDe from '@site/docs/img/git-pull-de.png';
import reposSk from '@site/docs/img/git-pull-sk.png';
import sheets from '@site/docs/img/sheets-grid.png';
import sheetsDe from '@site/docs/img/sheets-grid-de.png';
import sheetsSk from '@site/docs/img/sheets-grid-sk.png';
import slides from '@site/docs/img/office-slides.png';
import slidesDe from '@site/docs/img/office-slides-de.png';
import slidesSk from '@site/docs/img/office-slides-sk.png';

/** The handbook's own pictures of the apps, in the reader's language and in
 * the order of the words in screens.tsx. */
const shots: Record<string, string[]> = {
  en: [cloud, notes, repos, mail, slides, sheets, diagrams],
  sk: [cloudSk, notesSk, reposSk, mailSk, slidesSk, sheetsSk, diagramsSk],
  de: [cloudDe, notesDe, reposDe, mailDe, slidesDe, sheetsDe, diagramsDe],
};

export const shotsIn = (locale: string): string[] => shots[locale] ?? shots.en;
