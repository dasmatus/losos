/* Whether the wizard's first step shows within ten seconds: the bundle
 * draws it after the box's state arrives, so reading the body at once
 * raced it under load. Used by wizard.browser.ts. */
import type { Page } from 'playwright';

export const showsWizard = (page: Page): Promise<boolean> =>
  page
    .getByText(/Trust this box/i)
    .first()
    .waitFor({ timeout: 10_000 })
    .then(
      () => true,
      () => false,
    );
