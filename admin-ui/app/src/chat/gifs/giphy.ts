/* GIPHY, asked by the browser itself. GIPHY's API terms want every search
 * and every picture to go from the person's browser to GIPHY, never
 * through the box and never kept, so this is plain fetch and <img> with no
 * credentials and no referrer. The box only hands out the key and the
 * rating cap (config.ts); the page's policy lets just api.giphy.com and
 * GIPHY's picture hosts in (modules/options-chat-gifs.nix). */

import type { GiphySettings } from "./config";

/** GIPHY's addresses. */
export enum GiphyHost {
  Api = "https://api.giphy.com/v1/gifs",
  Media = "https://media.giphy.com/media",
  Page = "https://giphy.com/gifs",
}

/** One GIF as the picker shows it and a message carries it. */
export interface GiphyGif {
  id: string;
  title: string;
  /** Who made it, for the attribution GIPHY's terms ask for. */
  user: string;
  width: number;
  height: number;
  /** The picker's small picture. */
  preview: string;
}

/** What a sent GIF puts in its message, beside a link for other apps. */
export interface GifContent {
  provider: "giphy";
  id: string;
  title: string;
  user: string;
  w: number;
  h: number;
}

interface Rendition {
  url?: string;
  webp?: string;
  width?: string;
  height?: string;
}

interface RawGif {
  id?: string;
  title?: string;
  username?: string;
  user?: { display_name?: string; username?: string };
  images?: { fixed_width?: Rendition };
}

/** GIPHY's ids are letters and digits; nothing else becomes an address. */
export function giphyIdOk(id: unknown): id is string {
  return typeof id === "string" && /^[A-Za-z0-9]{1,64}$/.test(id);
}

/** The 200 px tall picture of a GIF, by its id alone. */
export function giphyPicture(id: string): string {
  return `${GiphyHost.Media}/${id}/200.webp`;
}

/** The GIF's page on GIPHY: what other Matrix apps get as the message. */
export function giphyPage(id: string): string {
  return `${GiphyHost.Page}/${id}`;
}

function toGif(raw: RawGif): GiphyGif | null {
  const still = raw.images?.fixed_width;
  const preview = still?.webp ?? still?.url;
  if (!giphyIdOk(raw.id) || preview === undefined || !preview.startsWith("https://")) return null;
  return {
    id: raw.id,
    title: (raw.title ?? "").trim(),
    user: raw.user?.display_name ?? raw.user?.username ?? raw.username ?? "",
    width: Number(still?.width ?? 200),
    height: Number(still?.height ?? 200),
    preview,
  };
}

/** One page of a search, or of what is trending when `query` is empty. */
export async function searchGiphy(settings: GiphySettings, query: string, offset: number, lang: string, signal?: AbortSignal): Promise<GiphyGif[]> {
  const words = query.trim();
  const parameters = new URLSearchParams({ api_key: settings.key, limit: "24", offset: String(offset), rating: settings.rating, bundle: "messaging_non_clips" });
  if (words !== "") {
    parameters.set("q", words.slice(0, 50));
    parameters.set("lang", lang);
  }
  const response = await fetch(`${GiphyHost.Api}/${words === "" ? "trending" : "search"}?${parameters.toString()}`, {
    credentials: "omit",
    referrerPolicy: "no-referrer",
    signal,
  });
  if (!response.ok) throw new Error(`GIPHY ${response.status}`);
  const body = (await response.json()) as { data?: RawGif[] };
  return (body.data ?? []).map(toGif).filter((gif): gif is GiphyGif => gif !== null);
}

/** A message's GIF, when it carries a well-formed one. */
export function gifOf(content: Record<string, unknown>): GifContent | null {
  const gif = content["org.losos.gif"];
  if (typeof gif !== "object" || gif === null) return null;
  const fields = gif as Record<string, unknown>;
  if (fields["provider"] !== "giphy" || !giphyIdOk(fields["id"])) return null;
  const size = (value: unknown): number => (typeof value === "number" && value > 0 && value < 4096 ? value : 200);
  return {
    provider: "giphy",
    id: fields["id"],
    title: typeof fields["title"] === "string" ? fields["title"].slice(0, 200) : "",
    user: typeof fields["user"] === "string" ? fields["user"].slice(0, 100) : "",
    w: size(fields["w"]),
    h: size(fields["h"]),
  };
}
