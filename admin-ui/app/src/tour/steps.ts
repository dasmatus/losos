/* The tour's steps: which scene, under which sidebar entry, with which
 * title and sentence, for whom, and on which boxes.
 *
 * Two tours share the scenes. The owner's is for whoever runs the box (an
 * administrator, or the spare key): what it does, what it lends, how it
 * keeps itself up to date and how to bring people in. The member's is for
 * everyone else, members and guests: what they can use here and where it
 * is, with nothing about running the box. Within each, the steps follow
 * the sidebar's order, so the teal pill only ever travels down it, and a
 * step with `needs` is there only on a box that reports that feature
 * (features.ts). */

import type { ReactNode } from "react";
import type { MessageKey } from "@/lib/i18n";
import { AgainScene } from "./again-scene";
import type { Audience, BoxFeatures, Feature } from "./features";
import type { MiniEntry } from "./mini-entries";
import { BAR, BEAT } from "./motion";
import { AboutScene } from "./about-scene";
import { BuilderScene } from "./builder-scene";
import { ChatScene } from "./chat-scene";
import { HistoryScene } from "./history-scene";
import { LendScene } from "./lend-scene";
import { MeshScene } from "./mesh-scene";
import { NameScene } from "./name-scene";
import { OverviewScene } from "./overview-scene";
import type { SceneProps } from "./parts";
import { PeopleScene } from "./people-scene";
import { ProfileScene } from "./profile-scene";
import { ReposScene } from "./repos-scene";
import { SignInScene } from "./sign-in-scene";
import { StorageScene } from "./storage-scene";
import { AppsScene } from "./store-scene";
import { TogetherScene } from "./together-scene";

export type SceneId =
  | "overview"
  | "welcome"
  | "together"
  | "apps"
  | "repos"
  | "storage"
  | "mesh"
  | "lend"
  | "chat"
  | "byName"
  | "builder"
  | "profile"
  | "signIn"
  | "people"
  | "history"
  | "about"
  | "again";

export interface SceneDef {
  id: SceneId;
  entry: MiniEntry;
  /** Frames in one loop: whole bars. */
  length: number;
  /** The frame shown when motion is reduced. */
  still: number;
  Scene: (props: SceneProps) => ReactNode;
  title: MessageKey;
  body: MessageKey;
  /** Whose tour it is in. */
  for: readonly Audience[];
  /** Only on a box that has this feature (features.ts). */
  needs?: Feature;
}

/** Every step of both tours, in the sidebar's order. */
export function allSteps(): readonly SceneDef[] {
  const both: readonly Audience[] = ["owner", "member"];
  const owner: readonly Audience[] = ["owner"];
  const member: readonly Audience[] = ["member"];
  const step = (id: SceneId, entry: MiniEntry, bars: number, still: number, Scene: SceneDef["Scene"], who: readonly Audience[], needs?: Feature): SceneDef => ({
    id,
    entry,
    length: bars * BAR,
    still,
    Scene,
    title: `tour.${id}.title` as MessageKey,
    body: `tour.${id}.body` as MessageKey,
    for: who,
    needs,
  });
  return [
    step("overview", "overview", 3, BEAT + 20, OverviewScene, owner),
    step("welcome", "overview", 3, BEAT + 20, OverviewScene, member),
    step("apps", "apps", 3, 7 * BEAT + 10, AppsScene, owner),
    step("together", "documents", 3, 6 * BEAT, TogetherScene, both, "office"),
    step("repos", "repos", 3, 5 * BEAT, ReposScene, both, "repos"),
    step("storage", "storage", 3, 4 * BEAT, StorageScene, owner),
    step("mesh", "mesh", 4, 2 * BAR, MeshScene, owner),
    step("lend", "market", 3, 8 * BEAT, LendScene, owner, "lend"),
    step("chat", "chat", 3, 8 * BEAT, ChatScene, both, "chat"),
    step("byName", "network", 3, 8 * BEAT, NameScene, owner, "byName"),
    step("builder", "look", 3, 7 * BEAT, BuilderScene, owner, "builder"),
    step("profile", "account", 2, 5 * BEAT, ProfileScene, both, "profile"),
    step("signIn", "account", 3, 8 * BEAT, SignInScene, member, "signIn"),
    step("people", "users", 3, 7 * BEAT, PeopleScene, owner, "people"),
    step("history", "history", 3, 4 * BEAT + 10, HistoryScene, owner),
    step("about", "about", 2, 4 * BEAT + 10, AboutScene, owner),
    step("again", "person", 3, 5 * BEAT, AgainScene, member),
  ];
}

/** The steps this person gets on this box. */
export function stepsFor(audience: Audience, features: BoxFeatures): readonly SceneDef[] {
  return allSteps().filter((s) => s.for.includes(audience) && (s.needs === undefined || features[s.needs]));
}

/** The sidebar the miniature draws for these steps: their entries in the
 *  real sidebar's order, Settings above the panes under it, and the
 *  person's own row at the foot. */
export function entriesFor(steps: readonly SceneDef[]): readonly MiniEntry[] {
  const order: readonly MiniEntry[] = ["overview", "apps", "documents", "repos", "cloud", "storage", "mesh", "market", "chat", "settings", "network", "look", "account", "users", "history", "about"];
  const settings: ReadonlySet<MiniEntry> = new Set(["network", "look", "account", "users", "history", "about"]);
  const used = new Set(steps.map((s) => s.entry));
  // Every tour starts on the Overview, whose recent files open LosOS Cloud.
  used.add("cloud");
  if (used.has("market")) used.add("mesh");
  if ([...used].some((entry) => settings.has(entry))) used.add("settings");
  return order.filter((entry) => used.has(entry));
}

/** The scene at `index` of `steps`, clamped into the list. */
export function sceneAt(steps: readonly SceneDef[], index: number): SceneDef {
  const first = steps[0] as SceneDef;
  return steps[Math.min(steps.length - 1, Math.max(0, index))] ?? first;
}
