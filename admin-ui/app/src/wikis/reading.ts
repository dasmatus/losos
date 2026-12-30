/* What LosOS Wiki's screen reads, and what each question is kept as
 * (src/repos/use-read.ts). Every answer is LosOS Repos's or LosOS Cloud's
 * for this person: who sees what is decided there. */
import { CloudError } from "@/cloud/error";
import type { Note } from "@/graph/sites/note-types-types";
import { site, sites } from "@/graph/sites/site";
import type { SiteHit, SiteListed } from "@/graph/sites/site-types";
import { git, type Wiki, type WikiHit, type WikiPage, type WikiSpace } from "@/repos/api";
import { start, type Question } from "@/repos/use-read";
import { openAt } from "./places";

/** A knowledge base as LosOS Cloud lists it (backend/src/cloud/notes/kb.rs). */
export interface KbSite extends SiteListed {
  audience: "anyone" | "box";
}

interface Sites {
  sites: KbSite[];
  hits: SiteHit[];
}

/** The sites this person may read, and with `q` the lines that hold it. Off
 *  the mesh there are none and the call answers 404. */
async function knowledgeBases(q: string): Promise<Sites> {
  try {
    return await sites<Sites>({ q: q === "" ? null : q }, { quiet: true });
  } catch (error) {
    if (error instanceof CloudError) return { sites: [], hits: [] };
    throw error;
  }
}

export const spacesRead: Question<{ wikis: WikiSpace[]; hits: WikiHit[] }> = { key: "wiki spaces", load: () => git.wikis("") };

export const basesRead: Question<Sites> = { key: "wiki bases", load: () => knowledgeBases("") };

export const notesRead = (slug: string): Question<Note[]> => ({
  key: `wiki notes ${slug}`,
  load: async () => (await site({ slug }, { quiet: true })).vault.notes,
});

export const spaceRead = (owner: string, repo: string): Question<Wiki> => ({
  key: `wiki space ${owner}/${repo}`,
  load: () => git.wiki(owner, repo),
});

/** A page of a space; no name is a space with no page yet. */
export const pageRead = (owner: string, repo: string, name: string): Question<WikiPage | null> => ({
  key: `wiki page ${owner}/${repo} ${name}`,
  load: () => (name === "" ? Promise.resolve(null) : git.wikiPage(owner, repo, name)),
});

export const hitsRead = (q: string): Question<{ git: WikiHit[]; kb: SiteHit[] }> => ({
  key: `wiki hits ${q}`,
  load: async () => {
    const [found, kb] = await Promise.all([git.wikis(q).catch(() => ({ hits: [] })), knowledgeBases(q)]);
    return { git: found.hits, kb: kb.hits };
  },
});

/** The lines of one space that hold `q`. */
export const spaceHitsRead = (owner: string, repo: string, q: string): Question<WikiHit[]> => ({
  key: `wiki hits ${owner}/${repo} ${q}`,
  load: () => git.wikiSearch(owner, repo, q),
});

/** Who reads a space's own site, or null for someone not signed in. */
export const readerRead: Question<Awaited<ReturnType<typeof git.me>> | null> = { key: "wiki reader", load: () => git.me().catch(() => null) };

/** Ask for all the screen at `path` needs, at once. */
export function readAhead(path: string): void {
  start(spacesRead, basesRead);
  const { pathname, search } = new URL(path, "http://box");
  const open = openAt(pathname, search);
  if (open.kind === "kb") start(notesRead(open.slug));
  if (open.kind !== "space") return;
  start(spaceRead(open.owner, open.repo));
  if (open.page !== "") start(pageRead(open.owner, open.repo, open.page));
}
