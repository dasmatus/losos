import { useMe, type OptionDoc } from "@/lib/api";
import type { SettingsPaneId } from "@/screens/settings/panes";

/* A box that joined a local edge gateway takes its options from it: the
 * gateway sets them once for all its boxes, and here they are read only.
 * lososd refuses a change to one as well (backend/src/losos/manage.rs). */

const managedPanes: ReadonlySet<SettingsPaneId> = new Set<SettingsPaneId>([
  "mesh",
  "users",
  "market",
  "network",
  "hardware",
  "security",
  "ai",
  "features",
  "advanced",
  "history",
]);

/** Whether the options on this pane are the gateway's to set. */
export function paneManaged(pane: SettingsPaneId): boolean {
  return managedPanes.has(pane);
}

export interface Gateway {
  url: string;
  /** Its name, or its address while the box has not heard one. */
  name: string;
  /** Its page for the boxes' settings. */
  page: string;
  /** Its page for their people. */
  people: string;
}

/** The gateway this box joined, or null. */
export function useGateway(): Gateway | null {
  const joined = useMe()?.managedBy;
  if (joined == null) return null;
  const url = joined.url.replace(/\/+$/, "");
  return { url: joined.url, name: joined.name ?? hostOf(url), page: `${url}/manage/settings`, people: `${url}/manage/people` };
}

/** That one option on the gateway's page of settings. */
export function optionPage(gateway: Gateway, option: string): string {
  return `${gateway.page}#${option}`;
}

/** Whether the gateway holds this one option on this box. */
export function heldByGateway(form: { fixed: boolean }, option: OptionDoc): boolean {
  return form.fixed && option.managed === true;
}

function hostOf(url: string): string {
  try {
    return new URL(url).host;
  } catch {
    return url;
  }
}
