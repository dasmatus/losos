import { hasToken } from "@/lib/api";
import { lastKept, readAhead } from "@/kept/use-kept";
import { remembered } from "@/offline/remembered";
import { chatToken } from "./ask";
import { reposPathname } from "./paths";
import { ask } from "./questions";
import type { Home } from "./tracker/api";
import { listing, plainProject, type Scope } from "./tracker/scope";
import { start, type Told } from "./use-read";
import { readSession, SessionKey, vouching } from "./who";

/* Everything the page at an address asks, asked at once: when a pointer
 * rests on a link to it, and again as it is drawn. Without this each part
 * of a page would ask only once the part around it had its answer. */

export function startReading(address: string): void {
  const alone = vouching();
  readAhead(SessionKey.Who, readSession);
  if (alone) return;
  const { pathname, searchParams } = new URL(address, window.location.origin);
  const parts = reposPathname(pathname).split("/").filter((part) => part !== "").map(decoded);
  const [first, second, ...rest] = parts;
  if (first === undefined) list();
  else if (first === "invited" && second === undefined) invited();
  else if (first === "issues") issues(parts.slice(1), searchParams);
  else if (second !== undefined) new RepoPages(first, second, searchParams).start(rest);
}

function decoded(part: string): string {
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
}

/** Whether someone seems to be signed in, before LosOS Repos has said so. */
function someone(): boolean {
  return hasToken() || chatToken() !== null || remembered() !== null;
}

function list(): void {
  start(someone() ? ask.mine() : ask.open());
}

function invited(): void {
  if (someone()) start(ask.mine());
}

function issues([first, second, third]: string[], params: URLSearchParams): void {
  if (!someone()) return;
  start(ask.home());
  const listed = (scope: Scope) => start(ask.issues(listing(scope, params).asked));
  const open = params.get("open");
  if (open !== null) start(ask.issue(open), ask.markdown());
  if (first === undefined) listed({ kind: "mine" });
  else if (first === "all") listed({ kind: "all" });
  else if (first === "inbox") start(ask.inbox());
  else if (first === "new-project") start(ask.mine());
  else if (first === "views") {
    const view = lastKept<Told<Home>>(ask.home().key)?.data?.views.find((v) => String(v.id) === second);
    if (view !== undefined) listed({ kind: "view", view });
  } else if (first === "p") {
    const key = (second ?? "").toUpperCase();
    if (third === "cycles") start(ask.issues(plainProject(key)));
    else listed({ kind: "project", project: { key }, backlog: third === "backlog" });
  } else {
    const key = first.toUpperCase();
    start(ask.issues(plainProject(key.split("-")[0] ?? "")), ask.issue(key), ask.markdown());
  }
}

class RepoPages {
  readonly #owner: string;
  readonly #name: string;
  readonly #params: URLSearchParams;

  constructor(owner: string, name: string, params: URLSearchParams) {
    this.#owner = owner;
    this.#name = name;
    this.#params = params;
  }

  start([page, ...rest]: string[]): void {
    const at = [this.#owner, this.#name] as const;
    const ref = this.#params.get("ref") ?? "";
    start(ask.repo(...at));
    if (page === undefined || page === "tree" || page === "blob") this.#code(rest.join("/"), ref);
    else if (page === "issues") start(ask.repoProject(...at));
    else if (page === "pulls" && rest[0] !== undefined) this.#pull(Number(rest[0]), rest[1]);
    else if (page === "pulls") start(ask.pulls(...at, this.#params.get("state") === "closed" ? "closed" : "open"), ask.pullCounts(...at));
    else if (page === "compare") this.#compare();
    else if (page === "commits" && rest[0] !== undefined) start(ask.commit(...at, rest[0], ref));
    else if (page === "commits") start(ask.branches(...at), ask.commits(...at, ref));
    else if (page === "branches") start(ask.branches(...at));
    else if (page === "worktrees") start(ask.worktrees(...at), ask.pulls(...at, "open"));
    else if (page === "settings") start(ask.chat(), ask.aiReviewer(...at));
  }

  #code(path: string, ref: string): void {
    const at = [this.#owner, this.#name] as const;
    start(ask.markdown(), ask.branches(...at), ask.contents(...at, path, ref));
    if (path === "") start(ask.readme(...at, ref));
  }

  #compare(): void {
    const at = [this.#owner, this.#name] as const;
    const [base, head] = [this.#params.get("base"), this.#params.get("head")];
    start(ask.branches(...at));
    if (base !== null && head !== null && head !== base) start(ask.compare(...at, base, head));
  }

  #pull(number: number, tab: string | undefined): void {
    if (!Number.isInteger(number) || number <= 0) return;
    const at = [this.#owner, this.#name, number] as const;
    start(ask.markdown(), ask.pull(...at), ask.lines(...at));
    if (tab === "files") start(ask.pullFiles(...at));
    else if (tab === "commits") start(ask.pullCommits(...at));
    else start(ask.comments(...at), ask.reviews(...at), ask.stack(...at), ask.aiReviewer(this.#owner, this.#name));
  }
}
