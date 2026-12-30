/* The questions the pages of LosOS Cloud ask before they are drawn, each
 * with the name its answer is kept under. All are quiet: a link only
 * pointed at asks too, and that must not send anybody to sign in. */
import * as account from "@/graph/cloud/account";
import * as files from "@/graph/cloud/files";
import type { Entry } from "@/graph/cloud/files-types";
import * as shares from "@/graph/cloud/mesh";
import * as pictures from "@/graph/cloud/photos";
import type { DocMeta, Incoming } from "./collab/api";
import type { Question } from "./reading";

const quiet = { quiet: true } as const;

export type ListKind = "recent" | "favorites" | "search";

export const folder = (path: string): Question<Entry[]> => ({
  key: `cloud/files/${path}`,
  ask: async () => (await files.folder({ path }, quiet)).entries,
});

export const file = (id: number): Question<Entry> => ({
  key: `cloud/file/${id}`,
  ask: () => files.fileById({ id }, quiet),
});

export function list(kind: ListKind, text: string): Question<Entry[]> {
  const asked = { recent: () => files.filesRecent(quiet), favorites: () => files.filesFavorite(quiet), search: () => files.filesSearch({ q: text }, quiet) };
  return { key: `cloud/${kind}/${kind === "search" ? text : ""}`, ask: async () => (await asked[kind]()).entries };
}

export const photos = { key: "cloud/photos", ask: () => pictures.photos(quiet) };

export const trash = {
  key: "cloud/trash",
  ask: async () => {
    const { entries, days } = await account.trash(quiet);
    return { days, items: [...entries].sort((a, b) => b.deleted - a.deleted) };
  },
};

export const devices = {
  key: "cloud/devices",
  ask: async () => [...(await account.devices(quiet)).devices].sort((a, b) => b.lastUsed - a.lastUsed || b.created - a.created),
};

export const connection = (token: string) => ({ key: `cloud/connect/${token}`, ask: () => account.connection({ token }, quiet) });

/** What other boxes shared with this person, and this person's address. */
export const incoming = {
  key: "cloud/shared",
  ask: async () => {
    const box = shares.meshBox(quiet).then((b) => b.me, () => "");
    return { items: await shares.sharesReceived<Incoming[]>(quiet), me: await box };
  },
};

/** A folder another box shares, and what is said of the share itself. */
export const sharedFolder = (share: string, inside: number | undefined) => ({
  key: `cloud/shared/${share}/${inside ?? ""}`,
  ask: async () => {
    const all = shares.sharesReceived<Incoming[]>(quiet).catch((): Incoming[] => []);
    return { entries: await shares.shareFolder({ id: share, folder: inside }, quiet), info: (await all).find((s) => s.id === share) ?? null };
  },
});

/** What the editor needs to know of a file edited together. */
export const document = (id: number, share?: string): Question<DocMeta> => ({
  key: `cloud/document/${id}/${share ?? ""}`,
  ask: () => shares.document<DocMeta>({ file: id, share }, quiet),
});
