import {useEffect} from 'react';
import {useLocation} from '@docusaurus/router';

/** Marks the words a reader searched for on the page an answer opened,
 * which carries them in its address (offline.ts). */
export function useMarks(): void {
  const {pathname, search} = useLocation();
  useEffect(() => {
    const words = new URLSearchParams(search).getAll('_highlight');
    if (words.length === 0) return;
    let undo = (): void => {};
    let live = true;
    void import('@easyops-cn/docusaurus-search-local/dist/client/client/utils/proxiedGenerated').then(({Mark}) => {
      const article = document.querySelector('article');
      if (!live || article === null || Mark === null) return;
      const marks = new Mark(article);
      marks.mark(words, {exclude: ['.theme-doc-toc-mobile > button']});
      undo = () => marks.unmark();
    });
    return () => {
      live = false;
      undo();
    };
  }, [pathname, search]);
}
