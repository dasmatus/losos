/* Where the text and files of a vault come from: LosOS Cloud for its owner,
 * a knowledge base's own address for its readers. */

export interface Hit {
  path: string;
  line: number;
  text: string;
}

/** Where a vault's text and files come from. */
export interface Source {
  text(path: string, signal?: AbortSignal): Promise<string>;
  /** The file at `path`, or the picture `inside` a packed diagram there. */
  fileUrl(path: string, inside?: { id: number; name: string }): string;
  /** Where a note opens: `sub` is "Heading" or "^block" or "". */
  href(path: string, sub: string): string;
  search(q: string, signal?: AbortSignal): Promise<Hit[]>;
}
