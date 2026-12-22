/* The first-run setup's steps for the handbook's pictures, each from a fresh
 * page and in any language: past the certificate, then the password, then
 * past the spare key. The waits let the wipe between two steps play out. */

import type { Page } from "playwright";

type Translate = (key: string) => string;

enum Walk {
  Password = "Correct-horse battery staple 1",
}

export async function wizardToPassword(page: Page, t: Translate): Promise<void> {
  // On an https page the browser trusts, the password is the first step.
  const name = page.locator('input[name="username"]');
  const stay = page.getByRole("button", { name: t("wizard.trust.stay") });
  const on = stay.or(page.getByRole("button", { name: t("wizard.nav.continue") })).first();
  await on.or(name).first().waitFor();
  if (!(await name.isVisible())) await on.click();
  await name.waitFor();
  await page.waitForTimeout(800);
}

export async function wizardSetPassword(page: Page, t: Translate): Promise<void> {
  await wizardToPassword(page, t);
  await page.locator('input[name="username"]').fill("matus");
  await page.locator('input[name="new-password"]').fill(Walk.Password);
  await page.locator('input[name="confirm-password"]').fill(Walk.Password);
  await page.getByRole("button", { name: t("wizard.signin.set") }).click();
  await page.getByRole("button", { name: t("wizard.signin.key.print") }).waitFor();
  await page.waitForTimeout(800);
}

export async function wizardToPasskey(page: Page, t: Translate): Promise<void> {
  await page.getByRole("button", { name: t("wizard.nav.continue") }).click();
  await page.getByRole("button", { name: t("wizard.passkey.notNow") }).waitFor();
  await page.waitForTimeout(800);
}
