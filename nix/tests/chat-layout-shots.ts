// The pictures of LosOS Chat's layout, for nix/tests/chat-browser.ts: the
// list with a thread under its conversation, the palette finding a person,
// and the list on a phone.

type Shot = (page, name: string) => Promise<void>;

export async function layoutShots(page, shot: Shot): Promise<void> {
  await shot(page, "layout");
  await page.keyboard.press("Control+Shift+P");
  await page.getByRole("combobox").fill("eva");
  await page.getByRole("option", { name: /Eva/ }).first().waitFor();
  await shot(page, "layout-palette");
  await page.keyboard.press("Escape");
  await page.setViewportSize({ width: 390, height: 844 });
  await shot(page, "layout-phone");
  await page.setViewportSize({ width: 1280, height: 900 });
}
