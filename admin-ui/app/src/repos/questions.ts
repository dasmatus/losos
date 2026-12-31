import { getProfiles } from "@/lib/api";
import { lastKept } from "@/kept/use-kept";
import { loadMdx } from "@/mdx/wasm";
import { chatRunsHere, git, type Pull } from "./api";
import { readCommit } from "./commit/api";
import { countPulls, listPulls, stackOf } from "./pull-list/api";
import { talk } from "./talk-api";
import { tracker, type Filter, type Home } from "./tracker/api";
import { plainProject } from "./tracker/scope";
import { start, tell, type Question, type Told } from "./use-read";

/* Every question the pages of LosOS Repos ask, by the name its answer is
 * kept under. A question's name says everything its answer depends on. */

type Asked = string | number | boolean | Filter;

function question<T>(name: string, about: Asked[], load: () => Promise<T>): Question<T> {
  return { key: `git ${name} ${JSON.stringify(about)}`, load };
}

/** One a page is drawn without, if it is slow or refused. */
function card<T>(name: string, about: Asked[], load: () => Promise<T>): Question<T> {
  return { ...question(name, about, load), card: true };
}

/** A pull request, and what its page asks once it is known. */
async function pull(o: string, r: string, n: number): Promise<Pull> {
  const pr = await git.pull(o, r, n);
  start(ask.reviewers(o, r, asksReviewers(pr)));
  if (pr.head.sha !== null) start(ask.checks(o, r, pr.head.sha));
  return pr;
}

/** Whether this person may ask someone to review `pr`. */
export function asksReviewers(pr: Pull): boolean {
  return pr.permission === "write" || pr.permission === "admin";
}

/** A repository's project, made on first ask by someone who may write the
 *  repository, and then missing from what was read of the projects before. */
async function repoProject(o: string, r: string) {
  const project = await tracker.repoProject(o, r);
  start(ask.issues(plainProject(project.key)));
  const home = lastKept<Told<Home>>(ask.home().key)?.data;
  if (home?.projects.some((p) => p.id === project.id) !== true) tell(ask.home(), await tracker.home());
  return project;
}

export const ask = {
  people: () => question("people", [], () => getProfiles().then(({ people }) => people)),
  /** The code that draws Markdown. */
  markdown: () => card("markdown", [], () => loadMdx().then(() => true)),
  chat: () => card("chat", [], () => chatRunsHere()),

  mine: () => question("mine", [], () => git.repos()),
  open: () => question("open", [], () => git.publicRepos()),
  repo: (o: string, r: string) => question("repo", [o, r], () => git.repo(o, r)),
  branches: (o: string, r: string) => question("branches", [o, r], () => git.branches(o, r)),
  /** An empty `ref` is the default branch, here and below. */
  contents: (o: string, r: string, path: string, ref: string) => question("contents", [o, r, path, ref], () => git.contents(o, r, path, ref)),
  readme: (o: string, r: string, ref: string) => question("readme", [o, r, ref], () => git.readme(o, r, ref).catch(() => null)),
  commits: (o: string, r: string, ref: string) => question("commits", [o, r, ref], () => git.commits(o, r, ref)),
  /** One commit and its changes; `ref` is the branch it was opened from. */
  commit: (o: string, r: string, sha: string, ref: string) => question("commit", [o, r, sha, ref], () => readCommit(o, r, sha, ref)),
  worktrees: (o: string, r: string) => question("worktrees", [o, r], () => git.worktrees(o, r)),
  compare: (o: string, r: string, base: string, head: string) => question("compare", [o, r, base, head], () => git.compare(o, r, base, head)),
  checks: (o: string, r: string, sha: string) => card("checks", [o, r, sha], () => git.checks(o, r, sha)),

  pulls: (o: string, r: string, state: "open" | "closed") => question("pulls", [o, r, state], () => listPulls(o, r, state)),
  pullCounts: (o: string, r: string) => card("pull counts", [o, r], () => countPulls(o, r)),
  stack: (o: string, r: string, n: number) => card("stack", [o, r, n], () => stackOf(o, r, n)),
  pull: (o: string, r: string, n: number) => question("pull", [o, r, n], () => pull(o, r, n)),
  pullCommits: (o: string, r: string, n: number) => question("pull commits", [o, r, n], () => git.pullCommits(o, r, n)),
  pullFiles: (o: string, r: string, n: number) => question("pull files", [o, r, n], () => git.pullFiles(o, r, n)),
  lines: (o: string, r: string, n: number) => question("lines", [o, r, n], () => git.lineComments(o, r, n)),
  comments: (o: string, r: string, n: number) => question("comments", [o, r, n], () => git.comments(o, r, n)),
  reviews: (o: string, r: string, n: number) => question("reviews", [o, r, n], () => git.reviews(o, r, n)),
  /** Whom a writer may ask; nobody else is told who works on it. */
  reviewers: (o: string, r: string, writer: boolean) =>
    card("reviewers", [o, r, writer], () => (writer ? git.collaborators(o, r) : Promise.resolve([]))),
  labels: (o: string, r: string) => card("labels", [o, r], () => talk.labels(o, r)),
  /** What `#12` of a repository is. */
  byNumber: (o: string, r: string, n: number) => question("by number", [o, r, n], () => talk.byNumber(o, r, n)),
  aiReview: (o: string, r: string, n: number) => question("ai review", [o, r, n], () => git.aiReview(o, r, n)),
  aiReviewer: (o: string, r: string) => card("ai reviewer", [o, r], () => git.aiReviewSetting(o, r)),

  home: () => question("home", [], () => tracker.home()),
  inbox: () => question("inbox", [], () => tracker.inbox()),
  issues: (filter: Filter & { limit?: number }) => question("issues", [filter], () => tracker.issues(filter)),
  issue: (key: string) => question("issue", [key], () => tracker.issue(key)),
  repoProject: (o: string, r: string) => question("repo project", [o, r], () => repoProject(o, r)),
};
