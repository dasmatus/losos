import type { Place } from "./markdown-place";

/** What the Markdown on a page may refer to. */
export interface Ctx {
  issueKeys: ReadonlySet<string> | null;
  /** The repository `#12` is a number of, `owner/name`. */
  repo: string | null;
  /** The page the box reads other sites' pictures for. */
  pictures: string | null;
  /** The file the text is, when it is one of a repository. */
  place: Place | null;
  t: (key: string) => string;
}
