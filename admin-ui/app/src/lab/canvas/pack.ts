/* Diagrams as one file: the box packs a diagram with its pictures into a
 * `.canvasx` and unpacks one opened from this computer, since browsers have
 * no xz. Pictures of a file from this computer are held here until the
 * diagram is saved. */

import { insideUrl, isPackedCanvas, packedPicture } from "@/lib/canvas-files";
import { api } from "./cloud";

/** A picture inside a packed diagram: its bytes in base64. */
interface Inside {
  name: string;
  mime: string;
  data: string;
}

/** The pictures of an open diagram that are in no file on the box. */
export type Held = ReadonlyMap<string, Inside>;

/** Where the pictures of a diagram being packed are, beside LosOS Cloud. */
export interface Pictures {
  held: Held;
  /** The packed file it was opened from. */
  from?: string | undefined;
}

export function nothingHeld(): Held {
  return new Map();
}

/** The diagram as a `.canvasx`, its pictures inside. */
export async function pack(name: string, text: string, pictures: Pictures): Promise<Blob> {
  const media = [...pictures.held.values()].filter((one) => text.includes(JSON.stringify(`media/${one.name}`)));
  const res = await api("/files/pack", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name, document: text, from: pictures.from, media }),
  });
  return res.blob();
}

/** A `.canvasx` from this computer, open. */
export async function unpack(file: Blob): Promise<{ text: string; held: Held }> {
  const res = await api("/files/unpack", { method: "POST", body: file });
  const { document, media } = (await res.json()) as { document: string; media: Inside[] };
  return { text: document, held: new Map(media.map((one) => [one.name, one])) };
}

/** Puts a copy of LosOS Cloud's picture `path` into packed file `id`, and
 *  answers with what a card names it by. */
export async function putInside(id: number, path: string): Promise<string> {
  const picture = await (await api(`/files/content?path=${encodeURIComponent(path)}`)).blob();
  const last = path.slice(path.lastIndexOf("/") + 1);
  const dot = last.lastIndexOf(".");
  // A name of its own: the one it has may be another picture's in there.
  const name = `${last.slice(0, dot)}-${crypto.randomUUID().slice(0, 8)}${last.slice(dot)}`;
  await api(`/office/media/${id}/${encodeURIComponent(name)}`, { method: "PUT", body: picture });
  return `media/${name}`;
}

export function isPicture(file: string): boolean {
  return /\.(png|jpe?g|gif|webp|svg|avif|bmp)$/i.test(file);
}

/** Where the picture a card names is read from, or null when it is out of
 *  this person's reach. */
export function pictureUrl(file: string, at: { held: Held; cloudFile: { path: string; id?: number } | null; elsewhere: boolean }): string | null {
  if (at.elsewhere) return null;
  const inside = packedPicture(file);
  const held = inside === null ? undefined : at.held.get(inside);
  if (held) return `data:${held.mime};base64,${held.data}`;
  const open = at.cloudFile;
  if (inside !== null && open?.id !== undefined && isPackedCanvas(open.path)) return insideUrl(open.id, inside);
  return `/cloud/api/files/content?path=${encodeURIComponent(file)}`;
}

/** Whether `text` names pictures that only a packed file can carry. */
export function namesInside(text: string): boolean {
  return /"(file|background)": "media\/[^"/]+"/.test(text);
}

