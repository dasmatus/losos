/** Publishes a draft release once every file is on it and matches its checksum. */

import { ReleaseChecksums } from "./release-checksums.ts";
import { ReleaseFiles, type ReleasePart } from "./release-files.ts";
import type { Release, ReleaseHost } from "./release-host.ts";
import { ReleaseVersion } from "./release-version.ts";

export class ReleasePublisher {
  constructor(
    private readonly host: ReleaseHost,
    private readonly leftOut: ReadonlySet<ReleasePart> = new Set(),
    private readonly pauseMs = 3000,
  ) {}

  /** Publishes every draft that is ready. One that is not waits for the next
   * build to finish, and this says what it waits for. */
  async publishReady(): Promise<void> {
    for (const release of await this.host.releases()) {
      const version = ReleaseVersion.parse(release.tag_name);
      if (!release.draft || !version) continue;
      const problems = await this.problems(release);
      if (problems.length === 0) await this.publish(release, version);
      else console.log(`${release.tag_name} stays a draft:\n  ${problems.join("\n  ")}`);
    }
  }

  /** Publishes one tag's draft, or fails with what keeps it back. */
  async publishTag(tag: string): Promise<void> {
    const version = ReleaseVersion.parse(tag);
    if (!version) throw new Error(`${tag} is not a release tag such as v1.0.0`);
    const release = (await this.host.releases()).find((one) => one.tag_name === tag);
    if (!release) throw new Error(`${tag} has no release; the Release workflow makes one`);
    if (!release.draft) throw new Error(`${tag} is published already`);
    const problems = await this.problems(release);
    if (problems.length > 0) throw new Error(`${tag} stays a draft:\n  ${problems.join("\n  ")}`);
    await this.publish(release, version);
  }

  /** What keeps a release from being published; nothing when it is ready. */
  async problems(release: Release): Promise<string[]> {
    const uploaded = release.assets.filter((asset) => asset.state === "uploaded");
    const names = new Set(uploaded.map((asset) => asset.name));
    const missing = new ReleaseFiles(release.tag_name, this.leftOut).missing(names);
    if (missing.length > 0) return missing.map((name) => `${name} is not there yet`);
    // Publishing a draft without a tag would make the tag, on today's main.
    if (!(await this.host.hasTag(release.tag_name))) return ["its tag does not exist"];
    const checksums = new ReleaseChecksums(new Map(uploaded.map((asset) => [asset.name, asset.digest ?? "unknown"])));
    const lists = uploaded.filter((asset) => ReleaseChecksums.isList(asset.name));
    const wrong = await Promise.all(lists.map(async (list) => checksums.wrong(list.name, await this.host.text(list))));
    return wrong.flat();
  }

  private async publish(release: Release, version: ReleaseVersion): Promise<void> {
    await this.host.setDraft(release.id, false);
    if (version.mustBeImmutable() && !(await this.isLocked(release.id))) {
      await this.host.setDraft(release.id, true);
      throw new Error(`GitHub did not lock ${version.tag()}, so it is a draft again. Turn on Settings, General, Releases, Enable release immutability, then run this workflow again.`);
    }
    console.log(`published ${version.tag()}`);
    await this.announce(version.tag());
  }

  private async isLocked(id: number): Promise<boolean> {
    for (let attempt = 0; attempt < 5; attempt += 1) {
      if ((await this.host.release(id)).immutable) return true;
      await Bun.sleep(this.pauseMs);
    }
    return false;
  }

  /** A release published with the workflow's token starts no workflow by
   * itself, so the ones that wait for `release: published` are started here. */
  private async announce(tag: string): Promise<void> {
    await this.host.startWorkflow("app-repos.yml", {});
    await this.host.startWorkflow("flatpark.yml", { tag });
  }
}
