import { userAppsRead } from "@/apps/use-user-apps";
import { getMe } from "@/lib/api";
import { readAhead as readPageAhead } from "@/people/page/use-page";
import { paneFromPath } from "@/lib/routes";
import { remembered } from "@/offline/remembered";
import { boxStatistics } from "@/statistics/box";
import { sharesRead } from "@/store/sharing/sharing-page";
import { assistantsRead, installedRead, storeAdmin } from "@/store/shop";
import { readSkillSources } from "@/store/skill-repos";
import { mcpsRead, servicesRead, skillsRead, templatesRead } from "@/store/use-catalogue";
import { deployedRead } from "@/store/use-store-deployed";
import { parseStoreView, storeViewsFor } from "@/store/views";
import { grantsRead } from "./agents-section";
import { start, type BoxRead } from "./box-read";
import { cloudHereRead } from "./cloud-here";
import { changesRead } from "./gateway-changes";
import { hiddenRead } from "./hidden-section";
import { hiveRead } from "./hive-section";
import { ownJobsRead, rentedJobsRead } from "./jobs-section";
import { filterFrom, logsRead } from "./logs-read";
import { machinesRead } from "./machines";
import { marketRead } from "./market";
import { meshStorageRead } from "./mesh-storage";
import { factorsRead } from "./own-factors";
import { windowsRead } from "./pane-account";
import { historyRead } from "./pane-history";
import { tagRead } from "./pane-tag";
import { DEFAULT_PANE, type SettingsPaneId } from "./panes";
import { passwordRulesRead } from "./password-rules-read";
import { picturesRead } from "./pictures-section";
import { settingsRead } from "./settings-read";
import { swarmRead } from "./swarm-section";
import { accessRead } from "./use-access";
import { accountRead } from "./use-account";
import { backupRead } from "./use-backup";
import { credentialsRead } from "./use-credentials";
import { domainsRead } from "./use-domains";
import { edgeRead } from "./use-edge";
import { moderationRead } from "./use-moderation";
import { peopleRead } from "./use-people";
import { problemsRead } from "./use-problems";
import { profileRead } from "./use-profile";
import { storageRead } from "./use-storage";
import { t3codeRead } from "./use-t3code";

/* What each pane asks the box before it can draw, all at once: a pane whose
 * sections asked one after another would be as slow as their sum. */

/** One question of any kind, sent. */
type Send = () => void;

function ask<S>(read: BoxRead<S>): Send {
  return () => start(read);
}

function accountReads(): Send[] {
  const name = getMe()?.name ?? remembered()?.user ?? null;
  const own = [ask(accountRead), ask(factorsRead), ask(grantsRead), ask(picturesRead), ask(passwordRulesRead)];
  return [...own, ask(windowsRead), ask(cloudHereRead), ...(name === null ? [] : [ask(profileRead(name)), () => readPageAhead(`/people/${name}`)])];
}

/** The Store's page at `?view=`, on top of what they all share. */
function storeReads(search: string): Send[] {
  const admin = storeAdmin();
  const asked = parseStoreView(new URLSearchParams(search).get("view"));
  const shared = [ask(installedRead), ask(assistantsRead)];
  switch (storeViewsFor(admin).find((view) => view.id === asked)?.id) {
    case "installed":
      return [...shared, ask(deployedRead)];
    case "mcp":
      return [...shared, ask(mcpsRead)];
    case "services":
    case "automation":
    case "files":
    case "media":
      return [...shared, ask(servicesRead)];
    case "skills":
      return [...shared, ask(skillsRead(readSkillSources().join(",")))];
    case "templates":
      return [...shared, ask(templatesRead)];
    case "sharing":
      return [...shared, ask(sharesRead)];
    default:
      return [...shared, ask(userAppsRead), ask(deployedRead), ask(admin ? servicesRead : mcpsRead)];
  }
}

function readsOf(pane: SettingsPaneId, search: string): Send[] {
  // The figures for administrators are not asked for by anyone else.
  const admin = getMe()?.admin !== false;
  switch (pane) {
    case "storage":
      return [ask(storageRead), ...(admin ? [ask(meshStorageRead)] : [])];
    case "mesh":
      return [ask(edgeRead), ask(hiveRead), ask(swarmRead), ...(admin ? [ask(changesRead), ask(ownJobsRead), ask(rentedJobsRead)] : [])];
    case "market":
      return [ask(edgeRead), ask(marketRead)];
    case "machines":
      return [ask(t3codeRead), ask(machinesRead), ask(cloudHereRead)];
    case "apps":
      return storeReads(search);
    case "statistics":
      return [ask(boxStatistics)];
    case "network":
      return [ask(edgeRead), ask(domainsRead), ask(hiddenRead)];
    case "credentials":
      return [ask(credentialsRead)];
    case "problems":
      return [ask(problemsRead)];
    case "account":
      return accountReads();
    case "users":
      return [ask(peopleRead), ask(passwordRulesRead)];
    case "moderation":
      return [ask(moderationRead)];
    case "access":
      return [ask(accessRead)];
    case "tag":
      return [ask(tagRead)];
    case "features":
      return [ask(edgeRead)];
    case "history":
      return [ask(historyRead)];
    case "logs":
      return [ask(logsRead(filterFrom(search)))];
    case "backup":
      return [ask(backupRead), ask(marketRead)];
    case "reset":
      return [ask(backupRead)];
    default:
      return [];
  }
}

/** Send a pane's questions, those not already answered, in one go. */
export function readPane(pane: SettingsPaneId, search: string): void {
  start(settingsRead);
  for (const send of readsOf(pane, search)) send();
}

/** The same for an address of this screen, before it is opened. */
export function readAhead(path: string): void {
  const cut = path.indexOf("?");
  const pathname = cut < 0 ? path : path.slice(0, cut);
  readPane(paneFromPath(pathname) ?? DEFAULT_PANE, cut < 0 ? "" : path.slice(cut));
}
