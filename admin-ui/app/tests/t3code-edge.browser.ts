/* The T3 Code on the box's edge on the Machines page
 * (screens/settings/t3code-edge.tsx) over GET /api/t3code/edge: its state,
 * its one code, the agents that run here, and an edge without it. */

import assert from './assert.ts';
import { launch, runner, serve } from './harness.ts';
import { Fixture, T3CodeBox } from './t3code-box.ts';
import type { Page } from 'playwright';

const { origin, close: closeServer } = await serve({ csp: true });
const browser = await launch();
const { check, finish } = runner();

const machine = (page: Page) => page.getByTestId('t3code-machine');
const onEdge = (page: Page) => page.getByTestId('t3code-edge');

class Open {
  static async with(edge: object, view: object = Fixture.view()): Promise<{ box: T3CodeBox; page: Page }> {
    const box = new T3CodeBox(view);
    box.answerEdge(edge);
    return { box, page: await box.open(browser, origin) };
  }
}

await check('while the edge waits, its one code is shown, and then the agents that run here', async () => {
  const { box, page } = await Open.with(Fixture.waiting());
  const row = onEdge(page);
  await row.getByText('T3 Code on the edge').waitFor();
  await row.getByText('Waiting for sign-in').waitFor();
  assert.equal(await row.getByLabel('Sign-in code').innerText(), Fixture.signIn().code);
  assert.equal(await row.getByLabel('Sign-in code').getAttribute('data-private'), '', 'presentation mode would show the code');
  assert.equal(await row.getByRole('link', { name: 'Open sign-in' }).getAttribute('href'), Fixture.signIn().url);
  await row.getByRole('button', { name: 'Copy' }).click();
  assert.equal(await page.evaluate(() => navigator.clipboard.readText()), Fixture.signIn().code);
  assert.equal(await machine(page).getByRole('status').innerText(), 'Ready');
  assert.equal(await page.getByLabel('Sign-in code').count(), 1);

  box.answerEdge(Fixture.edge('ready', { sessions: 2 }));
  await row.getByText('Connected').waitFor();
  await machine(page).getByText('2 agents are running here').waitFor();
  assert.equal(await page.getByLabel('Sign-in code').count(), 0);
  await box.done(page);
});

await check('one agent and none are said as such', async () => {
  for (const [sessions, words] of [[1, '1 agent is running here'], [0, '0 agents are running here']] as const) {
    const { box, page } = await Open.with(Fixture.edge('ready', { sessions }));
    await machine(page).getByText(words).waitFor();
    await box.done(page);
  }
});

await check('a machine that starts or failed says so beside the edge', async () => {
  const problem = 'qemu: could not access KVM';
  const cases = [['starting', 'Starting', {}], ['failed', 'Failed', { problem }]] as const;
  for (const [state, words, more] of cases) {
    const { box, page } = await Open.with(Fixture.edge('ready', { sessions: 1 }), Fixture.view(state, more));
    assert.equal(await machine(page).getByRole('status').innerText(), words);
    await onEdge(page).getByText('Connected').waitFor();
    assert.equal(await machine(page).getByText('1 agent is running here').count(), 0);
    if (state === 'failed') await machine(page).getByText(problem).waitFor();
    await box.done(page);
  }
});

await check('an edge that starts or failed says so without a code', async () => {
  for (const [state, words] of [['starting', 'Starting'], ['failed', 'Failed']] as const) {
    const { box, page } = await Open.with(Fixture.edge(state));
    await onEdge(page).getByText(words).waitFor();
    assert.equal(await page.getByLabel('Sign-in code').count(), 0);
    await box.done(page);
  }
});

await check('an edge without T3 Code, one that is silent and none at all are told apart', async () => {
  const cases = [
    ['notHosted', 'The edge does not host T3 Code for this box yet.', 0],
    ['noAnswer', 'The edge does not answer at the moment.', 0],
    ['noEdge', 'No edge is in reach', 1],
  ] as const;
  for (const [reason, words, links] of cases) {
    const { box, page } = await Open.with(Fixture.away(reason));
    await onEdge(page).getByText(words).waitFor();
    assert.equal(await onEdge(page).getByRole('link', { name: 'Open Mesh' }).count(), links, reason);
    assert.equal(await onEdge(page).getByText('losos.edgeGateway.t3code.boxes').count(), reason === 'notHosted' ? 1 : 0);
    assert.equal(await machine(page).getByRole('status').innerText(), 'Ready');
    assert.equal(await page.locator('[data-toast]').count(), 0);
    await box.done(page);
  }
});

await check('an address that is not the T3 sign-in is not linked', async () => {
  for (const url of ['https://accounts.t3.codes.evil.example/device', 'javascript:alert(1)', 'http://accounts.t3.codes/device']) {
    const { box, page } = await Open.with(Fixture.waiting({ url }));
    await onEdge(page).getByLabel('Sign-in code').waitFor();
    assert.equal(await onEdge(page).getByRole('link').count(), 0, `${url} was linked`);
    await box.done(page);
  }
});

await check('the edge is not asked while no machine can run', async () => {
  for (const view of [Fixture.blocked('mesh'), Fixture.kept()]) {
    const { box, page } = await Open.with(Fixture.edge('ready'), view);
    await page.getByTestId('t3code').waitFor();
    await Bun.sleep(1000);
    assert.equal(box.asksEdge(), 0);
    assert.equal(await onEdge(page).count(), 0);
    await box.done(page);
  }
});

await browser.close();
await closeServer();
finish();
