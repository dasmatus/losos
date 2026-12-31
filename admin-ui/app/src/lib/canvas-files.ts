/* The names of diagram files: `.canvasx`, one packed file with the diagram's
 * pictures inside it, and `.canvas`, the JSON Canvas that Obsidian writes. */

/** Whether `name` is a diagram, packed or not. */
export function isCanvas(name: string): boolean {
  return /\.canvasx?$/i.test(name);
}

/** Whether `name` is a packed diagram, which the box unpacks for the page. */
export function isPackedCanvas(name: string): boolean {
  return /\.canvasx$/i.test(name);
}

/** `name` without a diagram's extension. */
export function bareCanvas(name: string): string {
  return name.replace(/\.canvasx?$/i, "");
}

/** Where the picture `name` inside packed file `id` in LosOS Cloud is read. */
export function insideUrl(id: number, name: string): string {
  return `/cloud/api/office/media/${id}/${encodeURIComponent(name)}`;
}

/** The picture a packed diagram means by `file`, or null when it means a
 *  file outside itself. */
export function packedPicture(file: string): string | null {
  return /^media\/[^/]+$/.test(file) ? file.slice("media/".length) : null;
}
