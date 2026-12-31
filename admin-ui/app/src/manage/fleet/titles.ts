import type { OptionDoc } from "@/lib/api";
import { MESSAGES } from "@/i18n";
import type { MessageKey } from "@/lib/i18n";
import { ON_PANE } from "@/lib/on-pane";
import { featurePaneOwns, OWNED } from "@/lib/option-value";
import type { SettingsPaneId } from "@/screens/settings/panes";

/* Where an option stands on the gateway's page and what it is called: under
 * the pane that draws it on a box, in that pane's words. */

const titles: Readonly<Record<string, MessageKey>> = {
  hostName: "panes.network.called",
  "cloud.windows.enable": "panes.network.windows.show",
  "hidden.tor.enable": "panes.network.hidden.tor",
  "hidden.i2p.enable": "panes.network.hidden.i2p",
  sharingMyStorage: "panes.market.share.switch",
  sharingLocally: "panes.mesh.local.switch",
  "cluster.enable": "panes.mesh.join",
  "cluster.shareCompute": "panes.mesh.lend",
  "cluster.computeWindow.start": "panes.mesh.lendFrom",
  "cluster.computeWindow.end": "panes.mesh.lendUntil",
  "inference.lend.enable": "panes.market.lend.switch",
  "gpu.enable": "panes.hardware.gpu.title",
  "hardening.usbguard": "panes.security.usbguard.title",
  "hardening.malloc": "panes.security.malloc.title",
  "hardening.nosmt": "panes.security.nosmt.title",
  "cloud.trashDays": "panes.apps.site.trash",
  "repos.site.requireSignIn": "panes.apps.site.signIn",
  "repos.site.defaultPrivate": "panes.apps.site.private",
  "repos.site.pushCreate": "panes.apps.site.push",
  "updates.channel": "history.update.channel",
  "ai.disable": "settings.ai.master.title",
  "ai.office.enable": "settings.ai.office.title",
  "ai.thinking": "settings.ai.thinking.title",
  "ai.review.enable": "settings.ai.review.title",
  "ai.issues.enable": "settings.ai.issues.title",
  "assistant.enable": "settings.ai.assistant.title",
  "builder.enable": "settings.ai.builder.title",
  "tag.enable": "settings.ai.tag.title",
  "calls.agent.enable": "settings.ai.callsAgent.title",
  "cloud.photos.faces": "settings.ai.faces.title",
  "repair.enable": "repairs.settings.enable.title",
  "repair.automatic": "repairs.settings.automatic.title",
};

/** The message that names the option, or null: then its own name does. */
export function titleOf(name: string): MessageKey | null {
  const feature = `panes.features.${name.replace(/\.enable$/, "")}.title`;
  return titles[name] ?? (feature in MESSAGES ? (feature as MessageKey) : null);
}

/** The pane of a box that draws the option. */
export function paneOf(option: OptionDoc): SettingsPaneId {
  return OWNED[option.name]?.pane ?? ON_PANE[option.name] ?? (featurePaneOwns(option) ? "features" : "advanced");
}

/** The order the panes come in. */
export const paneOrder: readonly SettingsPaneId[] = [
  "network",
  "security",
  "mesh",
  "market",
  "apps",
  "ai",
  "features",
  "hardware",
  "history",
  "advanced",
];

/** Rows in the order `titles` gives, the others after them by name. */
export function inOrder(left: OptionDoc, right: OptionDoc): number {
  const names = Object.keys(titles);
  const place = (name: string) => (names.includes(name) ? names.indexOf(name) : names.length);
  return place(left.name) - place(right.name) || left.name.localeCompare(right.name);
}
