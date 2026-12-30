/* The Users pane of a box whose people an edge gateway keeps
 * (src/screens/settings/pane-users.tsx): it shows them and the rules, offers
 * no way to change them here, and leads to the gateway. */

import assert from './assert.ts';
import { runner } from './harness.ts';
import { closeAll, open, url } from './joined-box.ts';

const { check, finish } = runner();

console.log('admin-ui joined box people checks');

await check('the people are only shown, and the way to change them leads to the gateway', async () => {
  const { page, context, errors } = await open('/settings/users');
  const eva = page.locator('[data-person="eva"]');
  await eva.waitFor();
  assert.match(await page.getByTestId('managed-strip').innerText(), /Office edge keeps the people of this box/);
  assert.equal(await page.getByTestId('managed-strip').getByRole('link').getAttribute('href'), `${url}/manage/people`);
  for (const name of ['Access', 'New password', 'Remove', 'Reset two-factor']) {
    assert.equal(await eva.getByRole('button', { name }).count(), 0, `${name} is offered`);
  }
  assert.equal(await page.getByTestId('users-form').count(), 0, 'the box adds people itself');
  for (const one of await page.getByTestId('users-rules').getByRole('switch').all()) assert.equal(await one.isDisabled(), true);
  assert.equal(await page.getByTestId('password-rules-new').isDisabled(), true);
  assert.deepEqual(errors, []);
  await context.close();
});

await closeAll();
finish();
