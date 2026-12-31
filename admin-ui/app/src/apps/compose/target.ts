/* The Compose file of an app or of a service of the Store, read, checked and
 * saved through the box (backend/src/apps/editor.rs and
 * backend/src/store/service_editor.rs), so the page treats both alike. */

import { appCompose, appComposeCheck, appInstallCompose } from "@/graph/box/apps";
import type { ComposeVerdict } from "@/graph/box/apps-types";
import {
  storeServiceCompose,
  storeServiceComposeCheck,
  storeServiceComposeReset,
  storeServiceComposeSave,
} from "@/graph/box/store-compose";
import type { Deployed } from "@/lib/deployed";

/** What the page is open for. An app there is none of yet has no id. */
export interface ComposeTarget {
  kind: "app" | "service";
  id: string | null;
}

/** A Compose file and the files beside it, by path. */
export interface ComposeText {
  compose: string;
  files: Record<string, string>;
}

/** What the box has of it. */
export interface ComposeSource extends ComposeText {
  name: string;
  revision: string;
  /** The last version that ran, when this one does not. */
  worked: ComposeText | null;
  /** A service that somebody wrote this file for. */
  own: boolean;
}

export enum ComposePlace {
  Path = "/apps/compose",
  /** The revision of an app there is none of yet. */
  New = "new",
}

export function composeHref({ kind, id }: Pick<Deployed, "kind" | "id">): string {
  return `${ComposePlace.Path}?${new URLSearchParams({ [kind]: id }).toString()}`;
}

export function targetOf(search: string): ComposeTarget {
  const query = new URLSearchParams(search);
  const service = query.get("service");
  return service === null ? { kind: "app", id: query.get("app") } : { kind: "service", id: service };
}

export async function readCompose({ kind, id }: ComposeTarget): Promise<ComposeSource> {
  if (id === null) return { name: "", compose: "", files: {}, revision: ComposePlace.New, worked: null, own: true };
  if (kind === "service") return await storeServiceCompose<ComposeSource>({ id });
  const app = await appCompose<ComposeSource & { title: string | null }>({ release: id });
  return { ...app, name: app.title ?? id, own: true };
}

export function checkCompose({ kind, id }: ComposeTarget, text: ComposeText, release: string): Promise<ComposeVerdict> {
  const input = { compose: text.compose, files: text.files };
  return kind === "service" && id !== null
    ? storeServiceComposeCheck({ id, input })
    : appComposeCheck({ input: { ...input, release } });
}

export async function saveCompose(
  { kind, id }: ComposeTarget,
  { compose, files }: ComposeText,
  { release, title, revision }: { release: string; title: string; revision: string },
): Promise<void> {
  const input = { compose, files, revision };
  if (kind === "service" && id !== null) await storeServiceComposeSave({ id, input });
  else await appInstallCompose({ input: { ...input, release, title } });
}

/** Run a service as the Store has it again. */
export async function resetCompose(id: string): Promise<void> {
  await storeServiceComposeReset({ id });
}

/** The name the box keeps an app under, from the one a person typed. */
export function releaseOf(name: string): string {
  const plain = name.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
  return plain.replace(/[^a-z0-9]+/g, "-").replace(/^[^a-z]+|-+$/g, "").slice(0, 40).replace(/-+$/, "");
}
