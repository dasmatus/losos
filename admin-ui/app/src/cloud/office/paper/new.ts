import { isPackedCanvas } from "@/lib/canvas-files";
import { escapeText } from "@/mdx/escape";
import { CloudError, joinPath, upload, type Entry } from "../../api";

/* LosOS Office's own files: a document is `.paper`, a presentation
 * `.slides`, a letterhead template `.tmplt`, all MDX (src/mdx/), or the
 * packed `.paperx`, `.slidesx` and `.tmpltx`, one tar.xz that carries the
 * MDX and its pictures. A new one is packed: it lands in the folder as
 * "Untitled document.paperx" (then "Untitled document 2.paperx" and on),
 * the box packing the starter text, and opens in the editor, where its name is one
 * click from changing. A presentation starts with a title slide and one
 * more; a template starts with its title page.
 *
 * This file stays small on purpose: the file list and the openers import
 * it, and the editor itself is a chunk of its own. */

export type Kind = "paper" | "slides" | "tmplt";

/** Whether a file is one of LosOS Office's own documents. */
export function isPaper(name: string): boolean {
  return /\.(paper|slides|tmplt)x?$/i.test(name);
}

/** Whether a file is one of the packed (tar.xz) variants: `.paperx`,
 * `.slidesx` or `.tmpltx`. The box unpacks them for the editor; the pictures
 * live inside the file. */
export function isPacked(name: string): boolean {
  return /\.(paper|slides|tmplt)x$/i.test(name);
}

/** A file's name as the editor shows it: without its extension. */
export function shownName(name: string): string {
  return name.replace(/\.[^./]+$/, "") || name;
}

/** A file's extension with its dot, or "" when it has none. */
export function extensionOf(name: string): string {
  return name.slice(shownName(name).length);
}

export function kindOf(name: string): Kind {
  if (/\.slidesx?$/i.test(name)) return "slides";
  return /\.tmpltx?$/i.test(name) ? "tmplt" : "paper";
}

export interface Starter {
  /** The file's name without its extension. */
  name: string;
  title: string;
  /** Under the title on a presentation's first slide. */
  subtitle: string;
  /** The second slide's heading and its first point. */
  next: string;
  point: string;
}

/** Text as the editor writes it, so the first save changes nothing. */
export function starterText(kind: Kind, s: Starter): string {
  if (kind === "paper") return `# ${line(s.title)}\n`;
  if (kind === "tmplt") return `---\ntemplate: stn-01-6910\n---\n\n# ${line(s.title)}\n\n${line(s.subtitle)}\n\n<PageBreak />\n\n## ${line(s.next)}\n\n${line(s.point)}\n`;
  return (
    `<Slide layout="title">\n# ${line(s.title)}\n\n${line(s.subtitle)}\n</Slide>\n\n` +
    `<Slide layout="content">\n## ${line(s.next)}\n\n- ${line(s.point)}\n</Slide>\n`
  );
}

// The starter's words come from the translations; nothing in them may
// start markup.
function line(text: string): string {
  return escapeText(text.replace(/\n/g, " "), true);
}

/** Makes the file, under the first free name, and answers with it. */
export function createPaper(folder: string, kind: Kind, s: Starter): Promise<Entry> {
  return createFree(folder, s.name, `${kind}x`, starterText(kind, s));
}

/** `text` as `<stem>.<ext>` in `folder`, or "<stem> 2.<ext>" and on when
 * the name is taken. The box packs it when `ext` is a packed one. */
export async function createFree(folder: string, stem: string, ext: string, text: string): Promise<Entry> {
  const body = new Blob([text], { type: "text/plain" });
  for (let n = 1; n < 100; n++) {
    const name = n === 1 ? `${stem}.${ext}` : `${stem} ${n}.${ext}`;
    try {
      return await upload(joinPath(folder, name), body, { ifNew: true, pack: isPacked(name) || isPackedCanvas(name) }).done;
    } catch (err) {
      if (err instanceof CloudError && err.code === "exists") continue;
      throw err;
    }
  }
  throw new CloudError(409, "exists", "no free name");
}
