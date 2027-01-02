#!/usr/bin/env bun
// Starts the next minor release, one a week, once a lockfile refresh is on main
// and passed CI there (minor-release.yml).
//
//   bun .github/scripts/minor-release.ts            start it, or say what it waits for
//   bun .github/scripts/minor-release.ts --check    only say so
//   bun .github/scripts/minor-release.ts --due      whether this week's is still to come
//
// Needs a checkout of main with its history and tags.

import { MinorRelease, type ReleaseFacts } from "./minor-release-plan.ts";
import { GitHubReleases } from "./release-host.ts";
import { ReleasePublisher } from "./release-publisher.ts";
import { ReleaseWeek } from "./release-week.ts";
import { FILE, newestTag, readVersion } from "./sync-version.ts";

type Run = { status: string; conclusion: string | null; head_sha: string; event: string };

class MainState {
  private readonly host = GitHubReleases.fromEnvironment();

  async facts(): Promise<ReleaseFacts> {
    const tag = newestTag(await Bun.$`git ls-remote --tags --refs origin ${"v*"}`.text());
    const [newest, ci, scrubs, releases, head] = await Promise.all([
      this.newest(tag),
      this.ci(),
      this.runs("history-scrub.yml", "branch=main&per_page=1"),
      this.runs("release.yml", "per_page=20"),
      Bun.$`git rev-parse HEAD`.text(),
    ]);
    return {
      newestTag: tag,
      ...newest,
      ci,
      treeVersion: ci ? await this.treeVersion(tag, ci.commit) : "",
      scrubbed: scrubs[0]?.head_sha === head.trim() && scrubs[0].conclusion === "success",
      releasing: releases.some((run) => run.status !== "completed"),
    };
  }

  async start(release: MinorRelease): Promise<void> {
    await this.host.startWorkflow("release.yml", { version: release.version(), channel: "stable", commit: release.commit() });
  }

  /** A locked release can never get another file, so it is complete as it is. */
  private async newest(tag: string): Promise<Pick<ReleaseFacts, "unfinished" | "week">> {
    const release = (await this.host.releases()).find((one) => one.tag_name === tag);
    const week = new ReleaseWeek(release?.published_at ? new Date(release.published_at) : undefined, new Date());
    if (!release) return { unfinished: ["it has no release"], week };
    if (release.draft) return { unfinished: ["it is still a draft"], week };
    const unfinished = release.immutable ? [] : await new ReleasePublisher(this.host).problems(release);
    return { unfinished, week };
  }

  private async ci(): Promise<ReleaseFacts["ci"]> {
    const runs = await this.runs("ci.yml", "branch=main&event=push&status=completed&per_page=100");
    const last = runs.find((run) => run.conclusion !== "cancelled");
    return last && { commit: last.head_sha, conclusion: last.conclusion ?? "" };
  }

  /** The refresh writes the next minor into nix/version.nix (next-minor.ts). */
  private async treeVersion(tag: string, commit: string): Promise<string> {
    const between = await Bun.$`git merge-base --is-ancestor ${tag} ${commit} && git merge-base --is-ancestor ${commit} HEAD`.quiet().nothrow();
    if (between.exitCode !== 0) return "";
    return readVersion(await Bun.$`git show ${`${commit}:${FILE}`}`.text());
  }

  private async runs(workflow: string, query: string): Promise<Run[]> {
    const path = `repos/${Bun.env.GITHUB_REPOSITORY}/actions/workflows/${workflow}/runs?${query}`;
    return ((await Bun.$`gh api ${path}`.json()) as { workflow_runs: Run[] }).workflow_runs;
  }
}

const state = new MainState();
const facts = await state.facts();
const release = new MinorRelease(facts);
const reasons = release.waitsFor();
if (Bun.argv[2] === "--due") console.log(facts.week.due());
else if (reasons.length > 0) console.log(`v${release.version()} waits:\n  ${reasons.join("\n  ")}`);
else if (Bun.argv[2] === "--check") console.log(`v${release.version()} can be released from ${release.commit()}`);
else {
  await state.start(release);
  console.log(`started the release of v${release.version()} from ${release.commit()}`);
}
