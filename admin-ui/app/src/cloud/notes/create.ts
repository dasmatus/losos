import { folderOf, isNote } from "@/notes/links";
import type { Vault } from "@/notes/vault";
import { cloud, CloudError, joinPath } from "../api";
import { writeText } from "./api";
import { reloadVault } from "./vault-store";

/** Where a link to a note that does not exist yet puts it: the vault's top,
 *  as Obsidian does by default. Null when the link names nothing. */
export function pathForLink(vault: Vault, target: string): string | null {
  const name = (target.split("#")[0] ?? "").split("|")[0]?.trim() ?? "";
  if (name === "") return null;
  if (!name.includes("/")) return vault.freeName("", name);
  return isNote(name) ? name : `${name}.note`;
}

/** Writes an empty note, its folder first if the vault has none by that name. */
export async function createNote(root: string, vault: Vault, path: string): Promise<void> {
  const folder = folderOf(path);
  if (folder !== "" && !vault.index.folders.includes(folder)) {
    await cloud.mkdir(joinPath(root, folder)).catch((error: unknown) => {
      if (!(error instanceof CloudError && error.code === "exists")) throw error;
    });
  }
  await writeText(joinPath(root, path), "", { create: true });
  await reloadVault(root);
}
