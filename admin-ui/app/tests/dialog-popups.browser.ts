/* What opens from inside a dialog is painted over it and takes the press:
 * the four menus of the New issue dialog in LosOS Repos, and the people an
 * @ offers in its description. */

import type { Locator, Page } from 'playwright';
import assert from './assert.ts';
import { browser, check, closeServer, finish, open } from './tracker-page.ts';

const shots = Bun.env.DIALOG_SHOTS;

async function newIssue(options: Parameters<typeof open>[1] = {}) {
  const opened = await open('/issues?new=1&into=bt&title=Bold', options);
  const dialog = opened.page.locator('dialog[open]');
  await dialog.locator('[data-create-issue]').waitFor();
  return { ...opened, dialog };
}

/** Fails unless `popup` is what a press at each of its corners would reach. */
async function onTop(popup: Locator, what: string): Promise<void> {
  await popup.waitFor();
  // It fades in, and an invisible box takes a press too.
  await popup.page().waitForFunction((node) => {
    const look = getComputedStyle(node!);
    return look.opacity === '1' && look.scale === 'none';
  }, await popup.elementHandle());
  const covered = await popup.evaluate((node) => {
    const box = node.getBoundingClientRect();
    const inset = 6;
    const spots = [box.left + inset, box.right - inset].flatMap((x) => [box.top + inset, box.bottom - inset].map((y) => ({ x, y })));
    return spots.filter(({ x, y }) => !node.contains(document.elementFromPoint(x, y)));
  });
  assert.deepEqual(covered, [], `${what} is covered or outside the window`);
}

async function under(popup: Locator, trigger: Locator, what: string): Promise<void> {
  const [box, from] = [(await popup.boundingBox())!, (await trigger.boundingBox())!];
  const gap = Math.min(Math.abs(box.y - from.y - from.height), Math.abs(from.y - box.y - box.height));
  assert.ok(gap < 12, `${what} stands ${gap}px from what opened it`);
}

const shoot = async (page: Page, name: string) => {
  if (shots !== undefined) await page.screenshot({ path: `${shots}/${name}.png` });
};

for (const [size, viewport] of Object.entries({ desktop: { width: 1280, height: 900 }, phone: { width: 390, height: 844 } })) {
  await check(`${size}: each menu of the New issue dialog opens over it`, async () => {
    const { page, dialog, settle } = await newIssue({ viewport });
    for (const [name, button] of Object.entries({ state: 'Todo', priority: 'No priority', assignee: 'No one', labels: 'Labels' })) {
      const trigger = dialog.getByRole('button', { name: button });
      await trigger.click();
      const menu = page.locator(`[data-menu="${name}"]`);
      await onTop(menu, `the ${name} menu`);
      await under(menu, trigger, `the ${name} menu`);
      await shoot(page, `${size}-${name}`);
      await page.keyboard.press('Escape');
      await menu.waitFor({ state: 'detached' });
      assert.equal(await dialog.isVisible(), true, 'Escape in a menu closed the dialog too');
    }
    await settle();
    await page.close();
  });
}

await check('a pick from a menu reaches the dialog', async () => {
  const { page, dialog, settle } = await newIssue();
  await dialog.getByRole('button', { name: 'No one' }).click();
  await page.locator('[data-menu="assignee"]').getByText('Eva').click();
  await dialog.getByRole('button', { name: 'Eva' }).waitFor();
  await settle();
  await page.close();
});

await check('the people an @ offers are over the dialog, and one can be picked', async () => {
  const { page, dialog, settle } = await newIssue({ plain: true });
  const field = dialog.getByRole('textbox', { name: 'Description' });
  await field.click();
  await page.keyboard.type('@ev');
  const picker = page.getByTestId('mention-picker');
  const eva = picker.getByTestId('mention-option').filter({ hasText: '@eva' });
  await eva.waitFor();
  await onTop(picker, 'the list of people');
  await under(picker, field, 'the list of people');
  await shoot(page, 'mention');
  await eva.click();
  await picker.waitFor({ state: 'detached' });
  const stored = (await field.getAttribute('data-value')) ?? (await field.inputValue());
  assert.match(stored, /eva/i);
  await settle();
  await page.close();
});

await browser.close();
await closeServer();
finish();
