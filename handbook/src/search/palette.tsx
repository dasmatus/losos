import React, {useState, type ReactNode} from 'react';
import {useHistory} from '@docusaurus/router';
import {translate} from '@docusaurus/Translate';
import useBaseUrl from '@docusaurus/useBaseUrl';
import {PaletteList} from '@/palette/list';
import {closePalette} from '@/palette/store';
import {PaletteWindow} from '@/palette/window';
import {useChapters} from '../shell/chapters';
import {answerGroups, chapterGroups, type Row} from './rows';
import {useAnswers} from './use-answers';

function Search({initial}: {initial: string}): ReactNode {
  const [text, setText] = useState(initial);
  const history = useHistory();
  const baseUrl = useBaseUrl('/');
  const answers = useAnswers(baseUrl, text);
  const chapters = useChapters();
  const label = translate({id: 'losos.search.label', message: 'Search the handbook', description: 'Search popup: its field'});
  const choose = ({to}: Row, newTab: boolean): void => {
    // The rows of the last words, for the moment until these are looked up.
    if (text.trim() !== answers.query) return;
    closePalette();
    if (newTab) window.open(to, '_blank', 'noopener');
    else history.push(to);
  };
  return (
    <PaletteList
      text={text}
      query={text}
      onText={setText}
      label={label}
      placeholder={label}
      groups={text.trim() === '' ? chapterGroups(chapters) : answerGroups(answers, text, `${baseUrl}search/`)}
      onChoose={choose}
    />
  );
}

/** The web UI's search popup (admin-ui/app/src/palette/), over the handbook. */
export default function HandbookPalette(): ReactNode {
  return <PaletteWindow>{(initial) => <Search initial={initial} />}</PaletteWindow>;
}
