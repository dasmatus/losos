/* What the pages keep (src/kept/): one answer's life, and which of many
 * go when there is no more room. */
import assert from './assert.ts';
import { Answer, Pace } from '../src/kept/answer.ts';
import { Kept } from '../src/kept/kept.ts';
import { runner } from './harness.ts';

const { check, finish } = runner();

/** A box whose answers the test gives when it likes. */
class Box {
  readonly #asked: PromiseWithResolvers<string>[] = [];

  readonly load = (): Promise<string> => {
    const question = Promise.withResolvers<string>();
    this.#asked.push(question);
    return question.promise;
  };

  asked(): readonly PromiseWithResolvers<string>[] {
    return this.#asked;
  }
}

await check('the first answer settles the wait and is kept', async () => {
  const box = new Box();
  const answer = new Answer(box.load);
  assert.equal(answer.held(), null);
  box.asked()[0]!.resolve('one');
  await answer.ready;
  assert.equal(answer.held()?.value, 'one');
});

await check('what is forgotten is asked again, and nothing else', () => {
  const kept = new Kept();
  const box = new Box();
  const [old, other] = [kept.of('git repo ["eva","notes"]', box.load), kept.of('git repo ["eva","beds"]', box.load)];
  kept.forget((key) => key.includes('notes'));
  assert.notEqual(kept.of('git repo ["eva","notes"]', box.load), old);
  assert.equal(kept.of('git repo ["eva","beds"]', box.load), other);
});

await check('the newest question wins, whichever answer comes last', async () => {
  const box = new Box();
  const answer = new Answer(box.load);
  const again = answer.ask();
  box.asked()[1]!.resolve('new');
  await again;
  box.asked()[0]!.resolve('old');
  await Bun.sleep(0);
  assert.equal(answer.held()?.value, 'new');
});

await check('a change made on the page is not undone by an answer from before it', async () => {
  const box = new Box();
  const answer = new Answer(box.load);
  box.asked()[0]!.resolve('one');
  await answer.ready;
  const again = answer.ask();
  answer.put((last) => `${last} and two`);
  box.asked()[1]!.resolve('one');
  await again;
  assert.equal(answer.held()?.value, 'one and two');
});

await check('a refused refresh leaves what is on screen; a refused first question says why', async () => {
  const box = new Box();
  const answer = new Answer(box.load);
  box.asked()[0]!.resolve('one');
  await answer.ready;
  const again = answer.ask();
  box.asked()[1]!.reject(new Error('gone'));
  await again;
  assert.equal(answer.held()?.value, 'one');
  assert.equal(answer.failed(), null);

  const refused = new Answer(() => Promise.reject(new Error('no')));
  await refused.ready;
  assert.equal((refused.failed()?.error as Error).message, 'no');
});

await check('a slow answer ends the wait without one, and still arrives', async () => {
  const box = new Box();
  const answer = new Answer(box.load, Pace.CardMs);
  await answer.ready;
  assert.equal(answer.late(), true);
  await Bun.sleep(Pace.FreshMs);
  answer.refresh();
  assert.equal(box.asked().length, 1, 'asked again before the first answer had come');
  let told = 0;
  answer.subscribe(() => (told += 1));
  box.asked()[0]!.resolve('late');
  await Bun.sleep(0);
  assert.equal(told, 1);
  assert.equal(answer.late(), false);
  assert.equal(answer.held()?.value, 'late');
});

await check('the same name is asked for once; the least used go first; clearing forgets all', async () => {
  const kept = new Kept();
  let asked = 0;
  const load = async () => (asked += 1);
  assert.equal(kept.of('first', load), kept.of('first', load));
  assert.equal(asked, 1);
  for (let i = 0; i < 199; i++) kept.of(`page ${i}`, load);
  kept.find('first');
  kept.of('one more', load);
  assert.ok(kept.find('first') !== undefined);
  assert.equal(kept.find('page 0'), undefined);
  kept.clear();
  assert.equal(kept.find('first'), undefined);
  assert.equal(kept.cleared(), 1);
});

await check('a refused question is forgotten, a pending one is not', async () => {
  const kept = new Kept();
  const refused = kept.of('refused', () => Promise.reject(new Error('no')));
  kept.of('pending', () => new Promise(() => {}));
  await refused.ready;
  kept.forgetRefused();
  assert.equal(kept.find('refused'), undefined);
  assert.ok(kept.find('pending') !== undefined);
});

finish();
