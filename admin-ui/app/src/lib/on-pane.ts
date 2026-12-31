/* Options another pane draws an editor for, though they are lines of
 * overrides.nix (form.extra). The Advanced pane shows each with its value
 * and a link to that pane, so there is one place to change it. */
enum OnPane {
  "cloud.trashDays" = "apps",
  "repos.site.requireSignIn" = "apps",
  "repos.site.defaultPrivate" = "apps",
  "repos.site.pushCreate" = "apps",
  "inference.lend.enable" = "market",
  "inference.lend.memoryMiB" = "market",
  "cloud.windows.enable" = "network",
  "hidden.tor.enable" = "network",
  "hidden.i2p.enable" = "network",
  "updates.channel" = "history",
  "ai.disable" = "ai",
  "ai.office.enable" = "ai",
  "ai.thinking" = "ai",
  "ai.review.enable" = "ai",
  "ai.issues.enable" = "ai",
  "assistant.enable" = "ai",
  "builder.enable" = "ai",
  "tag.enable" = "ai",
  "calls.agent.enable" = "ai",
  "cloud.photos.faces" = "ai",
  "repair.enable" = "ai",
  "repair.automatic" = "ai",
}

/** The other pane that has this option, if one does. */
export function onPane(name: string): `${OnPane}` | undefined {
  return (OnPane as Readonly<Record<string, `${OnPane}`>>)[name];
}
