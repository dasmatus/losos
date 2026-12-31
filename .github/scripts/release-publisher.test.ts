import { expect, spyOn, test } from "bun:test";
import { LockedTags } from "./locked-tags.ts";
import { ReleaseFiles, ReleasePart } from "./release-files.ts";
import type { Release, ReleaseAsset, ReleaseHost } from "./release-host.ts";
import { ReleasePublisher } from "./release-publisher.ts";
import { ReleaseVersion } from "./release-version.ts";

/** GitHub in memory. `locks` is the repository's immutability setting. */
class FakeHost implements ReleaseHost {
  private readonly started: string[] = [];
  private readonly texts = new Map<string, string>();
  private tagExists = true;

  constructor(
    private readonly one: Release,
    private readonly locks = true,
  ) {}

  static complete(tag: string, locks = true): FakeHost {
    const names = new ReleaseFiles(tag).missing(new Set());
    const assets = names.map((name, id) => ({ id, name, state: "uploaded", digest: `sha256:${"a".repeat(64)}` }));
    const host = new FakeHost({ id: 7, tag_name: tag, draft: true, assets }, locks);
    for (const name of names) host.texts.set(name, `${"a".repeat(64)}  ${name.replace(/\.sha256$/, "")}\n`);
    return host;
  }

  without(name: string): this {
    this.one.assets = this.one.assets.filter((asset) => asset.name !== name);
    return this;
  }

  withoutTag(): this {
    this.tagExists = false;
    return this;
  }

  withText(name: string, text: string): this {
    this.texts.set(name, text);
    return this;
  }

  stillUploading(): this {
    this.one.assets[0].state = "starter";
    return this;
  }

  isDraft(): boolean {
    return this.one.draft;
  }

  workflows(): string[] {
    return this.started;
  }

  async releases(): Promise<Release[]> {
    return [this.one];
  }

  async release(): Promise<Release> {
    return this.one;
  }

  async hasTag(): Promise<boolean> {
    return this.tagExists;
  }

  async text(asset: ReleaseAsset): Promise<string> {
    return this.texts.get(asset.name) ?? "";
  }

  async setDraft(_id: number, draft: boolean): Promise<void> {
    this.one.draft = draft;
    this.one.immutable = !draft && this.locks;
  }

  async startWorkflow(file: string): Promise<void> {
    this.started.push(file);
  }
}

spyOn(console, "log").mockImplementation(() => {});

test("a complete draft is published, locked and announced", async () => {
  const host = FakeHost.complete("v1.0.0");
  await new ReleasePublisher(host, new Set(), 0).publishReady();
  expect(await host.release()).toMatchObject({ draft: false, immutable: true });
  expect(host.workflows()).toEqual(["app-repos.yml", "flatpark.yml"]);
});

test("a draft waits for its last file, and for one still uploading", async () => {
  const late = FakeHost.complete("v1.0.0").without("losos-android-v1.0.0.apk");
  await new ReleasePublisher(late, new Set(), 0).publishReady();
  expect(late.isDraft()).toBe(true);
  const uploading = FakeHost.complete("v1.0.0").stillUploading();
  await new ReleasePublisher(uploading, new Set(), 0).publishReady();
  expect(uploading.isDraft()).toBe(true);
});

test("a part can be left out by name, the installer cannot", async () => {
  const host = FakeHost.complete("v1.0.0").without("losos-ios-v1.0.0.ipa").without("losos-ios-v1.0.0.ipa.sha256");
  const publisher = new ReleasePublisher(host, ReleaseFiles.leaveOut("ios"), 0);
  await publisher.publishTag("v1.0.0");
  expect(host.isDraft()).toBe(false);
  expect(ReleaseFiles.leaveOut("android, ios")).toEqual(new Set([ReleasePart.Android, ReleasePart.Ios]));
  expect(() => ReleaseFiles.leaveOut("installer")).toThrow("without its installer");
  expect(() => ReleaseFiles.leaveOut("phone")).toThrow("no part of a release");
});

test("files of two runs do not go out together", async () => {
  const host = FakeHost.complete("v1.0.0");
  host.withText("SHA256SUMS", `${"b".repeat(64)}  losos-installer-v1.0.0.iso\n${"b".repeat(64)}  losos-demo-v1.0.0.qcow2\n`);
  const failed = new ReleasePublisher(host, new Set(), 0).publishTag("v1.0.0");
  await expect(failed).rejects.toThrow("losos-installer-v1.0.0.iso is not the file SHA256SUMS was made for");
  expect(host.isDraft()).toBe(true);
});

test("a draft without a tag, or an empty checksum, stays a draft", async () => {
  const untagged = FakeHost.complete("v1.0.0").withoutTag();
  await expect(new ReleasePublisher(untagged, new Set(), 0).publishTag("v1.0.0")).rejects.toThrow("its tag does not exist");
  const empty = FakeHost.complete("v1.0.0").withText("SHA256SUMS", "");
  await expect(new ReleasePublisher(empty, new Set(), 0).publishTag("v1.0.0")).rejects.toThrow("SHA256SUMS is empty");
});

test("with the setting off, 1.0.0 goes back to a draft and 0.9.2 goes out", async () => {
  const locked = FakeHost.complete("v1.0.0", false);
  await expect(new ReleasePublisher(locked, new Set(), 0).publishReady()).rejects.toThrow("did not lock v1.0.0");
  expect(locked.isDraft()).toBe(true);
  expect(locked.workflows()).toEqual([]);
  const early = FakeHost.complete("v0.9.2", false);
  await new ReleasePublisher(early, new Set(), 0).publishReady();
  expect(early.isDraft()).toBe(false);
});

test("the versions that are locked", () => {
  const locked = (tag: string) => ReleaseVersion.parse(tag)?.mustBeImmutable();
  expect(["v0.9.1", "v1.0.0-rc.1", "v1.0.0", "v12.3.4", "v1.0"].map(locked)).toEqual([false, true, true, true, undefined]);
});

test("the history scrub leaves locked tags where they are", () => {
  const lines = ["a b refs/heads/v1.0.0", "a b refs/tags/v0.9.1", "a b refs/tags/v0.9.2", "a b refs/tags/v1.0.0"];
  expect(new LockedTags(new Set(["v0.9.2"])).movable(lines)).toEqual(lines.slice(0, 2));
});
