// Unlocking LosOS Chat's messages with the recovery key, on a device without
// the passkey, for nix/tests/chat-browser.ts. The labels are src/i18n/chat.ts's.

export const unlockLabels: Record<string, [string, string, string, string]> = {
  en: ["Recovery key", "Unlock", "This device is unlocked", "Message keys"],
  sk: ["Kľúč na obnovenie", "Odomknúť", "Toto zariadenie je odomknuté", "Kľúče správ"],
  de: ["Wiederherstellungsschlüssel", "Entsperren", "Dieses Gerät ist entsperrt", "Nachrichtenschlüssel"],
};

/** A device without the passkey: a message it cannot read leads to Message
 *  keys, which asks for the passkey once more and takes the recovery key. */
export async function unlockWithKey(page, [field, button, , keys]: string[], key: string) {
  await page.getByRole("log").getByRole("button", { name: keys }).first().click();
  await page.locator('[data-chat-keys="needsClick"]').getByRole("button").first().click();
  await page.getByRole("dialog").getByRole("alert").waitFor();
  await page.getByRole("textbox", { name: field }).fill(key);
  await page.getByRole("button", { name: button, exact: true }).click();
}

/** Refuses the first passkey a page makes, as Safari does without a click. */
export async function refuseFirst(page) {
  await page.addInitScript(() => {
    const real = navigator.credentials.create.bind(navigator.credentials);
    let asked = 0;
    navigator.credentials.create = (options) => (++asked > 1 ? real(options) : Promise.reject(new DOMException("no click", "NotAllowedError")));
  });
  return page;
}

/** The first device after that refusal: Message keys has the passkey, and
 *  the list of conversations no second button for it. */
export async function keepWithPasskey(page, shot: (name: string) => Promise<void>) {
  await page.locator('[data-trust="new"]').waitFor();
  await page.waitForTimeout(5000);
  await shot("keys-list");
  await page.locator('[data-trust="new"]').click();
  await page.locator('[data-chat-keys="needsClick"]').waitFor();
  await shot("keys-dialog");
  await page.getByRole("button", { name: "Use a passkey" }).click();
  await page.locator('[data-trust="ready"]').waitFor();
  await page.getByRole("dialog", { name: "Message keys" }).waitFor({ state: "hidden" });
}
