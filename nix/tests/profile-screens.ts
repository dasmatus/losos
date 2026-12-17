/* The profile screens, from the laptop of nix/tests/profile-screens.nix.
 *
 *     bun profile-screens.ts <after|before> <dark|light> <out dir> <pictures dir>
 *
 * `after` walks the whole thing: Your account with no picture, the crop
 * dialog for a picture and for a banner, the colour, pronouns and line typed
 * in, the finished profile, the person card at the foot of the sidebar with
 * the banner behind it and its menu, and the picture in the Users pane. `before` is a box without profiles: Your account and the Users pane
 * as they were, at the same size and in the same state, for a pull
 * request's Before column. */

import { Shots } from './screens.ts';

const [MODE, SCHEME, OUT, PICTURES] = Bun.argv.slice(2);
const BASE = 'https://mattbox.local';
const PASSWORD = 'Correct-Horse-Battery-9';

const shots = new Shots(OUT, { feature: 'profiles', test: 'losos-profile-screens', base: BASE, scheme: SCHEME });

async function account(page) {
  await page.goto(shots.url('/settings/account'));
  await page.getByTestId('account-details').waitFor();
}

async function users(page) {
  await page.goto(shots.url('/settings/users'));
  await page.getByTestId('users-people').waitFor();
}

/* Open the crop dialog for `kind` with `picture`, move it, and use it. */
async function crop(page, kind: string, picture: string, slug: string, title: string) {
  const chooser = page.waitForEvent('filechooser');
  await page.getByTestId(`profile-${kind}-choose`).click();
  // With LosOS Cloud on the box, Choose is a menu: take this device.
  const device = page.getByTestId(`profile-${kind}-device`);
  if (await device.waitFor({ timeout: 3000 }).then(() => true, () => false)) await device.click();
  await (await chooser).setFiles(picture);
  const canvas = page.getByTestId('profile-crop-canvas');
  await canvas.waitFor();
  await page.locator('[data-testid=profile-crop-save]:not([disabled])').waitFor();
  const zoom = page.getByTestId('profile-crop-zoom');
  await zoom.fill('1.2');
  const b = (await canvas.boundingBox())!;
  await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2);
  await page.mouse.down();
  await page.mouse.move(b.x + b.width / 2 + 18, b.y + b.height / 2 + 10, { steps: 4 });
  await page.mouse.up();
  const save = page.getByTestId('profile-crop-save');
  await shots.take(page, slug, title, {
    action: { kind: 'click', target: 'use' },
    targets: { use: save, frame: canvas, zoom },
  });
  await save.click();
  await canvas.waitFor({ state: 'hidden' });
  await shots.toastsGone(page);
}

/* Type `text` a word at a time, one shot per word. */
async function typeWords(page, testid: string, text: string, slug: string, title: string) {
  const field = page.getByTestId(testid);
  await field.click();
  let typed = '';
  for (const [i, word] of text.split(' ').entries()) {
    const part = i === 0 ? word : ` ${word}`;
    await field.pressSequentially(part);
    typed += part;
    await shots.take(page, `${slug}-${i + 1}`, `${title}: “${typed}”`, {
      action: { kind: 'type', target: 'field' },
      targets: { field },
    });
  }
}

const page = await shots.open();
await shots.signIn(page, 'matus', PASSWORD);
await account(page);

if (MODE === 'before') {
  await shots.take(page, 'account', 'Your account', { targets: { details: page.getByTestId('account-details') } });
  await users(page);
  await shots.take(page, 'users', 'the Users pane', { targets: { people: page.getByTestId('users-people') } });
} else {
  const section = page.getByTestId('account-profile');
  await section.waitFor();
  await shots.take(page, 'account', 'Your account, with no picture yet', {
    action: { kind: 'click', target: 'choose' },
    targets: { profile: section, choose: page.getByTestId('profile-picture-choose') },
  });

  // Choose is one menu once LosOS Cloud is on the box: this device or LosOS Cloud.
  const menu = page.getByTestId('profile-picture-device');
  await page.getByTestId('profile-picture-choose').click();
  if (await menu.waitFor({ timeout: 3000 }).then(() => true, () => false)) {
    await shots.take(page, 'choose-menu', 'the Choose menu for the picture', {
      action: { kind: 'click', target: 'device' },
      targets: { device: menu, cloud: page.getByTestId('profile-picture-cloud') },
    });
    await page.keyboard.press('Escape');
    await menu.waitFor({ state: 'hidden' });
  }

  const details = page.getByTestId('account-details');
  await details.scrollIntoViewIfNeeded();
  await shots.take(page, 'details', 'Your details', { targets: { details } });
  await section.scrollIntoViewIfNeeded();

  await crop(page, 'picture', `${PICTURES}/picture.png`, 'crop-picture', 'the crop dialog for the picture');
  await shots.take(page, 'picture-set', 'the picture on the profile card', {
    action: { kind: 'click', target: 'choose' },
    targets: { card: page.getByTestId('profile-card'), choose: page.getByTestId('profile-banner-choose') },
  });

  await crop(page, 'banner', `${PICTURES}/banner.png`, 'crop-banner', 'the crop dialog for the banner');

  const rose = page.locator('[data-testid=profile-accent][data-accent=rose]');
  await shots.take(page, 'banner-set', 'the banner behind the picture', {
    action: { kind: 'click', target: 'colour' },
    targets: { card: page.getByTestId('profile-card'), colour: rose },
  });
  await rose.click();
  await typeWords(page, 'profile-pronouns', 'he/him', 'pronouns', 'pronouns');
  await typeWords(page, 'profile-about', 'Keeps the family photos and the code in one place.', 'about', 'a line about him');
  const save = page.getByTestId('profile-save');
  await shots.take(page, 'ready', 'ready to save', {
    action: { kind: 'click', target: 'save' },
    targets: { save, card: page.getByTestId('profile-card') },
  });
  await save.click();
  await page.locator('[data-testid=profile-save][disabled]').waitFor();
  await shots.toastsGone(page);
  await page.reload();
  await page.getByTestId('account-profile').waitFor();
  await page.getByTestId('signed-in-avatar').locator('img').waitFor();
  await shots.take(page, 'profile', 'the finished profile, and the picture in the top bar', {
    targets: { card: page.getByTestId('profile-card'), avatar: page.getByTestId('signed-in-as') },
  });

  // The person card at the foot of the sidebar: the banner blurred behind
  // it, and the whole card opening the menu.
  const card = page.getByTestId('signed-in-as');
  await card.locator('img').evaluateAll((imgs) =>
    Promise.all(imgs.map((img) => (img as HTMLImageElement).decode().catch(() => undefined))),
  );
  await shots.take(page, 'sidebar-card', 'the person card at the foot of the sidebar', {
    action: { kind: 'click', target: 'card' },
    targets: { card },
  });
  await card.click();
  const personMenu = page.locator('[data-slot=person-menu]');
  await personMenu.waitFor();
  await shots.take(page, 'sidebar-menu', 'the person menu, opened from the card', {
    targets: { card, menu: personMenu },
  });
  await page.keyboard.press('Escape');
  await personMenu.waitFor({ state: 'hidden' });

  await users(page);
  await shots.take(page, 'users', "everyone's picture on the Users pane", {
    targets: { people: page.getByTestId('users-people'), avatar: page.getByTestId('users-avatar').first() },
  });
}

await shots.finish();
