// The pictures of LosOS Chat's layout, for nix/tests/chat-browser.ts: the
// list under Chat in the sidebar with a thread under its conversation, the
// palette finding a person, a phone, the collapsed sidebar and another page.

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
  // Until the desktop sidebar is back, the shortcut opens the phone's sheet.
  await page.locator("[data-slot=sidebar-menu-item]").first().waitFor();
  await page.keyboard.press("Control+b");
  await page.getByTestId("sidebar-flyout-chat").hover();
  await page.getByTestId("sidebar-flyout-chat-menu").getByRole("button", { name: /Eva/ }).first().waitFor();
  await shot(page, "layout-rail");
  await page.mouse.move(900, 300);
  await page.keyboard.press("Control+b");
  const other = await page.context().newPage();
  await other.setViewportSize({ width: 1280, height: 900 });
  await other.goto(`${new URL(page.url()).origin}/storage`);
  const chat = other.locator("[data-slot=sidebar-menu-item]", { has: other.getByRole("link", { name: "Chat", exact: true }) });
  await chat.locator("[data-slot=sidebar-menu-action]").click();
  await chat.getByRole("link", { name: /Eva/ }).first().waitFor();
  await shot(other, "layout-other-page");
  await other.close();
}
