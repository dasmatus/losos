// Pictures of a presentation while it is given
// (admin-ui/app/src/cloud/office/present/), taken by
// nix/tests/office-paper-shots.ts with the presentation it wrote still open:
// the slides alone on the screen, the speaker's view N holds over them, and
// the two windows of a computer with two screens.

export async function presenting(s, p): Promise<void> {
  await p.getByTestId("paper-present").click();
  const show = p.getByTestId("paper-presenter");
  await show.waitFor();
  await p.keyboard.press("Home");
  await show.getByRole("heading", { name: "Untitled presentation" }).waitFor();
  await s.take(p, "presenting", "playing it full screen, from the first slide", { kind: "key", key: "ArrowRight" }, {
    slide: show,
  });

  await p.keyboard.press("n");
  await show.getByTestId("present-next").waitFor();
  await s.take(p, "presenting-notes", "one screen: N shows the next slide, the notes and the time", { kind: "key", key: "n" }, {
    speaker: show.getByTestId("present-speaker"),
  });
  await p.keyboard.press("n");

  // The slides in a window of their own, as on a second screen.
  const opened = p.context().waitForEvent("page");
  await p.keyboard.press("p");
  const slides = await opened;
  await slides.setViewportSize({ width: 1280, height: 720 });
  await slides.getByTestId("present-stage").click();
  await p.getByTestId("present-waiting").waitFor({ state: "detached" });
  await p.keyboard.press("End");
  await s.take(p, "presenting-speaker", "two screens: the speaker's view on the first", { kind: "none" }, {
    speaker: p.getByTestId("present-speaker"),
  });
  await s.take(slides, "presenting-second", "two screens: the slides alone on the second");
  await p.keyboard.press("Escape");
  await show.waitFor({ state: "detached" });
}
