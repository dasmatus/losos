import type { FileDiff } from "./file";

/* The changed files as folders, in the order the diff lists them. A folder
 * that holds nothing but one other folder is shown as one with it,
 * `admin-ui/app/src`. */

export interface TreeFolder {
  /** Its own name, or several joined by `/`. */
  name: string;
  path: string;
  entries: TreeEntry[];
}

export type TreeEntry = { folder: TreeFolder } | { file: FileDiff };

function inside(parent: TreeFolder, name: string): TreeFolder {
  for (const entry of parent.entries) if ("folder" in entry && entry.folder.name === name) return entry.folder;
  const folder: TreeFolder = { name, path: parent.path === "" ? name : `${parent.path}/${name}`, entries: [] };
  parent.entries.push({ folder });
  return folder;
}

function joined(folder: TreeFolder): TreeFolder {
  const entries = folder.entries.map((entry) => ("folder" in entry ? { folder: joined(entry.folder) } : entry));
  const [only] = entries;
  if (folder.path !== "" && entries.length === 1 && only !== undefined && "folder" in only) {
    return { ...only.folder, name: `${folder.name}/${only.folder.name}` };
  }
  return { ...folder, entries };
}

/** The files whose path has every word of `filter`, any case, in folders. */
export function buildTree(files: readonly FileDiff[], filter = ""): TreeFolder {
  const top: TreeFolder = { name: "", path: "", entries: [] };
  const wanted = filter.toLowerCase().split(/\s+/u).filter((word) => word !== "");
  for (const file of files) {
    const path = file.filename.toLowerCase();
    if (!wanted.every((word) => path.includes(word))) continue;
    file.filename.split("/").slice(0, -1).reduce(inside, top).entries.push({ file });
  }
  return joined(top);
}
