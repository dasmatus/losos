import call from '@site/docs/img/call-two.png';
import files from '@site/docs/img/cloud-files.png';
import filesDe from '@site/docs/img/cloud-files-de.png';
import filesSk from '@site/docs/img/cloud-files-sk.png';
import photos from '@site/docs/img/cloud-photos.png';
import photosDe from '@site/docs/img/cloud-photos-de.png';
import photosSk from '@site/docs/img/cloud-photos-sk.png';
import pull from '@site/docs/img/git-pull.png';
import pullDe from '@site/docs/img/git-pull-de.png';
import pullSk from '@site/docs/img/git-pull-sk.png';

export type Shots = {photos: string; pull: string; call: string; files: string};

/** What hangs on the wall of each floor, from the handbook's own pictures.
 * The call has one picture for every language. */
const shots: Record<string, Shots> = {
  en: {photos, pull, call, files},
  sk: {photos: photosSk, pull: pullSk, call, files: filesSk},
  de: {photos: photosDe, pull: pullDe, call, files: filesDe},
};

export const shotsIn = (locale: string): Shots => shots[locale] ?? shots.en;
