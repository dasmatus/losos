/* Made by scripts/graph.ts from backend/graphql/pictures.graphql: change that. */

export interface PictureSettings {
  /** everyone, strangers or nobody. */
  blur: string;
  /** Chat IDs and mail addresses, in lower case. */
  trusted: string[];
  nudityCheck: boolean;
  /** Private details blacked out and asked about (components/details.tsx). */
  detailsCheck: boolean;
  age: AgeMark | null;
  /** Marked as a child: the warning stays on and `nobody` is refused. */
  child: boolean;
  /** Marked as an adult: `nobody` may be chosen. */
  mayShowAll: boolean;
}

export interface AgeMark {
  /** adult or child. */
  age: string;
  /** binance for a finished Binance purchase, admin for an administrator in People. */
  by: string;
  /** Seconds since 1970. */
  since: number;
}

export interface PicturesSettingsSetInput {
  /** everyone: all but trusted senders' pictures arrive blurred. strangers: only those of people not on this box, in the contacts or trusted. nobody: none. nobody needs an adult mark. */
  blur?: string | null;
  nudityCheck?: boolean | null;
  detailsCheck?: boolean | null;
}

export interface PicturesTrustInput {
  /** A chat ID such as @ana:box.local, or a mail address. */
  id: string;
  trusted: boolean;
}

export interface PictureSender {
  shown: boolean;
  because: string | null;
  nudityCheck: boolean;
}
