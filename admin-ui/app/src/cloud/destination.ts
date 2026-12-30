/* The addresses of LosOS Cloud that stand for another one. Mail, Chat and
 * the rest link a file as /cloud/open/<id> (lib/intents.ts openFileHref)
 * rather than each keeping a list of which app takes which file: the
 * openers are registered here, so Cloud decides. With no opener the file is
 * shown in its folder, marked. A Markdown file from the file list is
 * /cloud/notes/open?file=<path>, which opens it in its vault: the folder
 * holding `.obsidian` above it, else its own folder. */
import * as graph from "@/graph/cloud/notes";
import { prepareScreen } from "@/lib/screens";
import { inCloud } from "./address";
import { parentOf } from "./api";
import { noteHref } from "./notes/api";
import { openersFor, openersSettled } from "./openers";
import { file } from "./questions";
import type { Question } from "./reading";

async function openerOf(id: number): Promise<string> {
  try {
    const [entry] = await Promise.all([file(id).ask(), openersSettled()]);
    const href = openersFor(entry)[0]?.href(entry) ?? `/cloud/files?fileid=${entry.id}`;
    // Diagrams is another screen: the page before stays until it is here.
    if (!inCloud(href)) await prepareScreen(href);
    return href;
  } catch {
    return "/cloud/files";
  }
}

async function noteOf(path: string): Promise<string> {
  const { root } = await graph.vaultRoot({ path }, { quiet: true });
  const vault = root ?? parentOf(path);
  return noteHref(vault, vault === "" ? path : path.slice(vault.length + 1));
}

/** Where an address of LosOS Cloud leads; null when it is a place itself. */
export function destination(path: string, search: string): Question<string | null> {
  const opened = /^\/cloud\/open\/([^/]+)$/.exec(path)?.[1];
  if (opened !== undefined) return { key: `cloud/open/${opened}`, ask: () => openerOf(Number(opened)) };
  if (path !== "/cloud/notes/open") return { key: "cloud/open", ask: () => Promise.resolve(null) };
  const note = new URLSearchParams(search).get("file") ?? "";
  return { key: `cloud/open/note/${note}`, ask: () => noteOf(note) };
}
