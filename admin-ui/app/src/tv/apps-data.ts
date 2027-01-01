/* The television's app screens read the same same-origin APIs the desk does,
 * but never the way the desk does: its calls to LosOS Cloud reload the page on
 * a 401 (src/cloud/api.ts), and this screen's whole point is to stay put when
 * a remote is in someone's hand. LosOS Cloud and LosOS Repos are asked through
 * their GraphQL functions with the session alone, which leaves the desk's
 * signed-out hooks be.
 *
 * Every other request here is a plain GET with the session cookie, an
 * explicit JSON Accept, no cache and an AbortController from the caller. A
 * refused session becomes a `signedOut` state the screen draws as a static
 * panel; it never navigates away. */

import * as React from "react";
import { myRepos, repoSearch } from "@/graph/repos/repos";
import { trackerHome } from "@/graph/repos/tracker";
import { trackerIssues } from "@/graph/repos/tracker-issues";
import { GitError } from "@/repos/ask";
import type { Entry, Photo } from "@/cloud/api";
import { CloudError } from "@/cloud/error";
import { folder } from "@/graph/cloud/files";
import { photos } from "@/graph/cloud/photos";
import type { Repo } from "@/repos/api";
import type { Home as TrackerHome, Issue, WorkflowState } from "@/repos/tracker/api";
import type { SettingsResponse } from "@/lib/api";

export type TvLoad<T> =
  | { readonly state: "loading" }
  | { readonly state: "ready"; readonly data: T }
  | { readonly state: "signedOut" }
  | { readonly state: "error"; readonly status: number };

/** One read, reduced to the four states a television can draw. */
export async function tvGet<T>(url: string, signal?: AbortSignal): Promise<TvLoad<T>> {
  let response: Response;
  try {
    response = await fetch(url, {
      method: "GET",
      credentials: "same-origin",
      cache: "no-store",
      headers: { Accept: "application/json" },
      ...(signal === undefined ? {} : { signal }),
    });
  } catch (error) {
    if (signal?.aborted === true) throw error;
    return { state: "error", status: 0 };
  }

  if (response.status === 401 || response.status === 403) return { state: "signedOut" };
  if (!response.ok) return { state: "error", status: response.status };

  try {
    return { state: "ready", data: (await response.json()) as T };
  } catch {
    return { state: "error", status: 0 };
  }
}

/** One question to LosOS Cloud, reduced the same way. */
async function tvAsk<T>(asked: Promise<T>, signal?: AbortSignal): Promise<TvLoad<T>> {
  try {
    return { state: "ready", data: await asked };
  } catch (error) {
    if (signal?.aborted === true) throw error;
    const status = error instanceof CloudError ? error.status : 0;
    return status === 401 || status === 403 ? { state: "signedOut" } : { state: "error", status };
  }
}

/** What LosOS Repos answered, reduced to the same four states. */
async function tvRead<T>(asked: Promise<T>): Promise<TvLoad<T>> {
  try {
    return { state: "ready", data: await asked };
  } catch (error) {
    if (!(error instanceof GitError)) throw error;
    if (error.status === 401 || error.status === 403) return { state: "signedOut" };
    return { state: "error", status: error.status };
  }
}

export interface TvFilesData {
  readonly entries: readonly Entry[];
}

export const tvFiles = (signal?: AbortSignal): Promise<TvLoad<TvFilesData>> =>
  tvAsk(folder({ path: "" }, { signal, quiet: true }), signal);

export interface TvPhotosData {
  readonly photos: readonly Photo[];
}

export const tvPhotos = (signal?: AbortSignal): Promise<TvLoad<TvPhotosData>> =>
  tvAsk(photos({ signal, quiet: true }), signal);

export interface TvReposData {
  readonly repos: readonly Repo[];
  /** A signed-out visitor can still read the public repositories. */
  readonly guest: boolean;
}

/** Signed in reads the owner's repositories. A refused session falls back to
 *  the public index, so the screen still shows something true when it can;
 *  a refused index is a plain signed-out state. */
export async function tvRepos(signal?: AbortSignal): Promise<TvLoad<TvReposData>> {
  const mine = await tvRead(myRepos<readonly Repo[]>({ signal, sessionOnly: true }));
  if (mine.state === "ready") return { state: "ready", data: { repos: mine.data, guest: false } };
  if (mine.state === "loading") return { state: "loading" };
  if (mine.state === "error") return { state: "error", status: mine.status };

  const guest = await tvRead(repoSearch<{ data: readonly Repo[] }>({ limit: 200 }, { signal, sessionOnly: true, visitors: true }));
  if (guest.state === "ready") return { state: "ready", data: { repos: guest.data.data, guest: true } };
  if (guest.state === "loading") return { state: "loading" };
  if (guest.state === "error") return { state: "error", status: guest.status };
  return { state: "signedOut" };
}

export interface TvIssuesData {
  readonly states: readonly WorkflowState[];
  readonly issues: readonly Issue[];
  readonly people: readonly { login: string; fullName: string }[];
}

/** The tracker home carries the states; the issue list carries the boards.
 *  Both have to answer before a column can be named, so a missing half is a
 *  single error rather than a half-drawn board. */
export async function tvIssues(signal?: AbortSignal): Promise<TvLoad<TvIssuesData>> {
  const home = await tvRead(trackerHome<TrackerHome>({ signal, sessionOnly: true }));
  if (home.state !== "ready") return home;
  const list = await tvRead(trackerIssues<{ issues: readonly Issue[] }>({ sort: "manual" }, { signal, sessionOnly: true }));
  if (list.state !== "ready") return list;

  const seen = new Set<number>();
  const states: WorkflowState[] = [];
  for (const project of home.data.projects ?? []) {
    for (const state of project.states ?? []) {
      if (seen.has(state.id)) continue;
      seen.add(state.id);
      states.push(state);
    }
  }
  return {
    state: "ready",
    data: { states, issues: list.data.issues ?? [], people: home.data.people ?? [] },
  };
}

/** GET /api/settings, with the same normalization getSettings() applies:
 *  older lososd builds omit sharingLocally, which reads as off, not as an
 *  unknown value. */
export async function tvSettings(signal?: AbortSignal): Promise<TvLoad<SettingsResponse>> {
  const load = await tvGet<SettingsResponse>("/api/settings", signal);
  if (load.state !== "ready") return load;
  return { state: "ready", data: { ...load.data, sharingLocally: load.data.sharingLocally ?? false } };
}

/* The hooks share one effect. Each exported hook passes a module-level loader,
 * so the effect's dependency is stable and a render never refetches. */
function useLoad<T>(load: (signal: AbortSignal) => Promise<TvLoad<T>>): TvLoad<T> {
  const [state, setState] = React.useState<TvLoad<T>>({ state: "loading" });
  React.useEffect(() => {
    let live = true;
    const controller = new AbortController();
    void load(controller.signal)
      .then((next) => {
        if (live && !controller.signal.aborted) setState(next);
      })
      .catch(() => {
        /* an abort means the screen went away; no state to set */
      });
    return () => {
      live = false;
      controller.abort();
    };
  }, [load]);
  return state;
}

export function useTvFiles(): TvLoad<TvFilesData> {
  return useLoad(tvFiles);
}

export function useTvPhotos(): TvLoad<TvPhotosData> {
  return useLoad(tvPhotos);
}

export function useTvRepos(): TvLoad<TvReposData> {
  return useLoad(tvRepos);
}

export function useTvIssues(): TvLoad<TvIssuesData> {
  return useLoad(tvIssues);
}

export function useTvSettings(): TvLoad<SettingsResponse> {
  return useLoad(tvSettings);
}
