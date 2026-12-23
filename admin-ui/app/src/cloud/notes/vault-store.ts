/* The vault this page has open, listed once for everything that shows it:
 * the Notes page, the notes under Cloud in the sidebar and the notes in the
 * search. Only the Notes page keeps listing it while it is on screen. */

import * as React from "react";
import { Vault, type VaultIndex } from "@/notes/vault";
import { cloud, CloudError, isAbort } from "../api";

enum Place {
  /** The vault that Notes opens by itself, a folder in the person's home. */
  Default = "Notes",
  Page = "/cloud/notes",
  Remembered = "losos-notes-vault",
}

export interface VaultState {
  vault: Vault | null;
  error: unknown;
}

const nothing: VaultState = { vault: null, error: null };
const states = new Map<string, VaultState>();
const signatures = new Map<string, string>();
const listed = new Map<string, number>();
const listeners = new Set<() => void>();

function publish(root: string, state: VaultState): void {
  states.set(root, state);
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

function signature(index: VaultIndex): string {
  const rows = [...index.notes, ...index.canvases].map((note) => `${note.path}\t${note.etag}`);
  return [...rows, ...index.files.map((file) => file.path), ...index.folders].join("\n");
}

/** Whether this address is the Notes page. */
export function onNotesPage(path = window.location.pathname): boolean {
  return path.replace(/\/$/, "") === Place.Page;
}

/** The vault named in a Notes address, else the one this tab had open. */
export function openVault(path = window.location.pathname, search = window.location.search): string {
  if (onNotesPage(path)) return new URLSearchParams(search).get("vault") ?? Place.Default;
  try {
    return window.sessionStorage.getItem(Place.Remembered) ?? Place.Default;
  } catch {
    return Place.Default;
  }
}

export function isDefaultVault(root: string): boolean {
  return root === Place.Default;
}

function remember(root: string): void {
  try {
    window.sessionStorage.setItem(Place.Remembered, root);
  } catch {
    // Storage refused: the other pages show the default vault.
  }
}

/** A GET of LosOS Cloud's API that never reloads the page: the sidebar and
 *  the search are also drawn for someone LosOS Login has not signed in. */
export async function quietGet<T>(path: string, signal?: AbortSignal): Promise<T> {
  const response = await fetch(`/cloud/api${path}`, { credentials: "same-origin", signal: signal ?? null });
  if (!response.ok) throw new CloudError(response.status, "internal", response.statusText);
  return (await response.json()) as T;
}

/** Lists a vault again; what shows it is told only when something changed. */
export async function reloadVault(root: string, signal?: AbortSignal): Promise<void> {
  const index = await quietGet<VaultIndex>(`/notes/vault?path=${encodeURIComponent(root)}`, signal);
  listed.set(root, Date.now());
  const next = signature(index);
  if (signatures.get(root) === next && (states.get(root)?.vault ?? null) !== null) return;
  signatures.set(root, next);
  publish(root, { vault: new Vault(index), error: null });
}

/** The first listing. Notes makes its default vault on first use. */
async function openRoot(root: string, signal: AbortSignal): Promise<void> {
  try {
    await reloadVault(root, signal).catch(async (error: unknown) => {
      if (error instanceof CloudError && error.status === 401) window.location.reload();
      if (!isDefaultVault(root) || !(error instanceof CloudError) || error.status !== 404) throw error;
      await cloud.mkdir(root);
      await reloadVault(root, signal);
    });
    remember(root);
  } catch (error) {
    if (!isAbort(error)) publish(root, { vault: states.get(root)?.vault ?? null, error });
  }
}

function forget(root: string): void {
  try {
    if (window.sessionStorage.getItem(Place.Remembered) === root) window.sessionStorage.removeItem(Place.Remembered);
  } catch {
    // Storage refused: nothing was kept.
  }
  for (const listener of listeners) listener();
}

/** Lists a vault once for the sidebar. One that is gone, or not there yet,
 *  shows no notes and is not made. */
export async function listVault(root: string, signal: AbortSignal): Promise<void> {
  await reloadVault(root, signal).catch((error: unknown) => {
    if (error instanceof CloudError && error.status === 404) forget(root);
  });
}

/** A vault for one search: the one listed in the last half minute, or a new
 *  listing. */
export async function recentVault(root: string, signal: AbortSignal): Promise<Vault | null> {
  if (Date.now() - (listed.get(root) ?? 0) > 30_000) await listVault(root, signal);
  return shownVault(root);
}

export function shownVault(root: string): Vault | null {
  return states.get(root)?.vault ?? null;
}

/** The vault to show beside this address; it follows one that is forgotten. */
export function useVaultRoot(path: string, search: string): string {
  const read = (): string => openVault(path, search);
  return React.useSyncExternalStore(subscribe, read, read);
}

export function useVaultState(root: string): VaultState {
  return React.useSyncExternalStore(subscribe, () => states.get(root) ?? nothing, () => nothing);
}

/** The Notes page's vault, listed every few seconds while the page is shown,
 *  so links and the graph follow what is typed here and on other devices. */
export function useOpenVault(root: string): VaultState {
  React.useEffect(() => {
    const controller = new AbortController();
    void openRoot(root, controller.signal);
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible") reloadVault(root, controller.signal).catch(() => {});
    }, 5000);
    return () => {
      controller.abort();
      window.clearInterval(timer);
    };
  }, [root]);
  return useVaultState(root);
}
