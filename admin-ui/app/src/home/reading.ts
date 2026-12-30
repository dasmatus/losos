/* What the Overview's cards read from the box, by name, so the page can ask
 * for all of it at once before it opens. */
import { chatPeople } from "@/graph/box/chat";
import { me as myself } from "@/graph/repos/accounts";
import { pulls as pullsOf } from "@/graph/repos/pulls";
import { myRepos } from "@/graph/repos/repos";
import { trackerHome } from "@/graph/repos/tracker";
import { trackerIssues } from "@/graph/repos/tracker-issues";
import { getSettings, getState, getStorage, type SettingsResponse, type StateResponse } from "@/lib/api";
import type { Entry } from "@/cloud/api";
import { recentCloudFiles } from "@/lib/cloud-files";
import { canHandTo } from "@/lib/intents";
import { known } from "@/repos/ask";
import type { Issue as PullRequest, Repo } from "@/repos/api";
import type { Home, Issue, Project } from "@/repos/tracker/api";

export interface Person {
  userId: string;
  displayName: string;
}

export interface Waiting {
  repo: Repo;
  pulls: PullRequest[];
}

export interface Assigned {
  project: Project;
  issue: Issue;
}

export interface BoxFacts {
  settings: SettingsResponse;
  boxState: StateResponse;
}

export interface Disk {
  usedBytes: number;
  totalBytes: number;
}

/** Each card's reading. The names are what the answers are kept as. */
export class Reading {
  /** The files the person changed last. */
  static files(this: void): Promise<Entry[]> {
    return recentCloudFiles();
  }

  /** Everyone Chat can reach on this box. */
  static async people(this: void): Promise<Person[]> {
    return (await chatPeople<{ people?: Person[] }>({ anonymous: true })).people ?? [];
  }

  /** The owned repositories with open pull requests, asked of all at once,
   *  the busiest first. */
  static async repos(this: void): Promise<Waiting[]> {
    if (!(await known())) return [];
    const [me, repos] = await Promise.all([myself(), myRepos<Repo[]>()]);
    const mine = repos.filter((repo) => repo.owner.login === me.login && !repo.empty).slice(0, 40);
    const asked = await Promise.all(
      mine.map(async (repo) => ({
        repo,
        pulls: await pullsOf<PullRequest[]>({ owner: repo.owner.login, repo: repo.name, state: "open" }).catch(() => [] as PullRequest[]),
      })),
    );
    return asked
      .filter((r) => r.pulls.length > 0)
      .map((r) => ({ repo: r.repo, pulls: [...r.pulls].sort((a, b) => b.updated_at.localeCompare(a.updated_at)) }))
      .sort((a, b) => b.pulls.length - a.pulls.length || b.pulls[0]!.updated_at.localeCompare(a.pulls[0]!.updated_at));
  }

  /** The open issues given to the person, the most urgent first. */
  static async boards(this: void): Promise<Assigned[]> {
    if (!(await known())) return [];
    const [home, { issues }] = await Promise.all([
      trackerHome<Home>(),
      trackerIssues<{ issues: Issue[] }>({ assignee: "me", category: "active", sort: "priority" }),
    ]);
    return issues.flatMap((issue) => {
      const project = home.projects.find((p) => p.id === issue.projectId);
      return project === undefined ? [] : [{ project, issue }];
    });
  }

  static async box(this: void): Promise<BoxFacts> {
    const [settings, boxState] = await Promise.all([getSettings(), getState()]);
    return { settings, boxState };
  }

  /** The box's df reading; null from one that cannot measure itself. */
  static async disk(this: void): Promise<Disk | null> {
    const { usedBytes, totalBytes } = await getStorage();
    return usedBytes === null || totalBytes === null ? null : { usedBytes, totalBytes };
  }
}

type Name = Exclude<keyof typeof Reading, "prototype">;

/** Every reading this person's Overview may make. */
export function readings(): Name[] {
  const all: Name[] = ["files", "repos", "boards", "box", "disk"];
  return canHandTo("chat") ? [...all, "people"] : all;
}
