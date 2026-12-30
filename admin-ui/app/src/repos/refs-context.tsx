import * as React from "react";
import { useIssueKeys } from "./tracker/store";

/* The repository a page is about, so that Markdown on it can link `#12` and
 * `LOS-12` without every component between them passing it on. */

export interface Refs {
  /** `owner/name`. */
  repo: string;
  issueKeys: ReadonlySet<string>;
  /** The page, below LosOS Repos' API, for pictures of other sites. */
  pictures: string;
}

export const RefsContext = React.createContext<Refs | null>(null);

export function PullRefs({ repo, number, children }: { repo: string; number: number; children: React.ReactNode }) {
  const issueKeys = useIssueKeys();
  const value = React.useMemo(() => ({ repo, issueKeys, pictures: `repos/${repo}/issues/${number}` }), [repo, number, issueKeys]);
  return <RefsContext.Provider value={value}>{children}</RefsContext.Provider>;
}
