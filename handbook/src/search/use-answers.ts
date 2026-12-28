import {useEffect, useState} from 'react';
import {ask, prepare, type Answer} from './offline';

/** `query` is the one the items answer, which can be older than the text. */
export type Answers = {state: 'idle' | 'looking' | 'ready' | 'failed'; query: string; items: Answer[]};

/** What the handbook has for a query. The answers to the last one stay
 * until the next are in, so the list does not blink at every letter. */
export function useAnswers(baseUrl: string, query: string): Answers {
  const [answers, setAnswers] = useState<Answers>({state: 'idle', query: '', items: []});
  const wanted = query.trim();
  useEffect(() => {
    // A failure shows once something is asked.
    prepare(baseUrl).catch(() => {});
  }, [baseUrl]);
  useEffect(() => {
    if (wanted === '') {
      setAnswers({state: 'idle', query: '', items: []});
      return;
    }
    let live = true;
    setAnswers((last) => ({...last, state: 'looking'}));
    ask(baseUrl, wanted).then(
      (items) => live && setAnswers({state: 'ready', query: wanted, items}),
      () => live && setAnswers({state: 'failed', query: wanted, items: []}),
    );
    return () => {
      live = false;
    };
  }, [baseUrl, wanted]);
  return answers;
}
