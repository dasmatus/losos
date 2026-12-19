import type { Locator, Page } from 'playwright';

/**
 * Opens the command palette with its chord and gives back its search field.
 * The chord is pressed again only while the field stays away: on a loaded
 * machine the first press can land before the page listens for it.
 */
export const openPalette = async (page: Page): Promise<Locator> => {
  const field = page.getByRole('combobox', { name: /^Search pages/ });
  for (let tries = 0; tries < 3; tries += 1) {
    await page.keyboard.press('Control+Shift+P');
    const shown = await field.waitFor({ timeout: 10_000 }).then(
      () => true,
      () => false,
    );
    if (shown) return field;
  }
  return field;
};
