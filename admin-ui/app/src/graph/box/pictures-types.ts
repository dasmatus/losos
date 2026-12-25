/* Made by scripts/graph.ts from backend/graphql/pictures.graphql: change that. */

export interface PictureSettings {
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
  age: string;
  /** A finished Binance purchase, or an administrator in People. */
  by: string;
  /** Seconds since 1970. */
  since: number;
}

export interface PicturesSettingsSetInput {
  blur?: string | null;
  nudityCheck?: boolean | null;
  detailsCheck?: boolean | null;
}

export interface PicturesTrustInput {
  id: string;
  trusted: boolean;
}

export interface PictureSender {
  shown: boolean;
  because: string | null;
  nudityCheck: boolean;
}
