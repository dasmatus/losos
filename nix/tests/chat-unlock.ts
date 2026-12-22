// Unlocking LosOS Chat's messages with the recovery key, on a device without
// the passkey, for nix/tests/chat-browser.ts. The labels are src/i18n/chat.ts's.

export const unlockLabels: Record<string, [string, string, string, string]> = {
  en: ["Unlock messages", "Recovery key", "Unlock", "This device is unlocked"],
  sk: ["Odomknúť správy", "Kľúč na obnovenie", "Odomknúť", "Toto zariadenie je odomknuté"],
  de: ["Nachrichten entsperren", "Wiederherstellungsschlüssel", "Entsperren", "Dieses Gerät ist entsperrt"],
};

/** A device without the passkey: the button asks for it once more, then
 *  opens the recovery key. */
export async function unlockWithKey(page, [unlock, field, button]: string[], key: string) {
  await page.locator('[data-chat-keys="needsClick"]').getByRole("button", { name: unlock }).click();
  await page.locator('[data-chat-keys="fallback"]').getByRole("button", { name: unlock }).click();
  await page.getByRole("textbox", { name: field }).fill(key);
  await page.getByRole("button", { name: button, exact: true }).click();
}
