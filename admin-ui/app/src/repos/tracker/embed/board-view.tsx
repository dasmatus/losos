/* `<Board>` drawn live: the issues its props pick, as a list or as a column
 * per kind of state, each a link to the issue in LosOS Repos. The reader
 * sees only issues of projects they may read; the server leaves the rest
 * out of the answer. */

import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { boardFilter, boardHref, type BoardProps } from "@/mdx/tracker-embed";
import { CATEGORY_ORDER, tracker, type Issue } from "../api";
import { CATEGORY_NAME, StateIcon } from "../parts";
import { Reach, reachOf, useLive } from "./live";
import { IssueLine } from "./row";

function IssueLink({ issue, compact, linked }: { issue: Issue; compact?: boolean; linked: boolean }) {
  return (
    <a
      href={linked ? `/repos/issues/${issue.key}` : undefined}
      target="_blank"
      rel="noopener noreferrer"
      className="flex items-center rounded-control px-2 py-1.5 no-underline hover:bg-sunk"
    >
      <IssueLine issue={issue} compact={compact} />
    </a>
  );
}

/** `linked` is off in the editor, where a click selects the board. */
export function BoardView({ props, linked }: { props: Partial<BoardProps>; linked: boolean }) {
  const t = useT();
  const filter = boardFilter(props);
  const key = JSON.stringify(filter);
  const live = useLive((signal) => tracker.issues(filter, signal), key);
  const reach = reachOf(live);
  const issues = reach === Reach.Shown ? (live.data ?? []) : [];
  const title = props.title || [t("office.embed.issues"), ...(filter.project ?? [])].join(" ");
  const columns = CATEGORY_ORDER.map((c) => ({ c, issues: issues.filter((i) => i.state.category === c) })).filter((col) => col.issues.length > 0);
  return (
    <div className="not-prose my-2 rounded-card border border-line bg-surface p-2 text-[13.5px]" data-board-embed={reach} data-count={issues.length}>
      <div className="flex items-center gap-2 px-2 pb-1.5">
        <a href={linked ? boardHref(props) : undefined} target="_blank" rel="noopener noreferrer" className="min-w-0 flex-1 truncate font-medium text-ink no-underline hover:underline">
          {title}
        </a>
        {reach === Reach.Shown && <span className="shrink-0 text-[12px] text-muted tabular-nums">{issues.length}</span>}
      </div>
      {reach !== Reach.Shown || issues.length === 0 ? (
        <div className="px-2 py-1.5 text-muted">
          {t(reach === Reach.Loading ? "office.embed.loading" : reach === Reach.Down ? "office.embed.down" : reach === Reach.Hidden ? "office.embed.hidden" : "office.embed.empty")}
        </div>
      ) : props.layout === "board" ? (
        <div className={cn("grid gap-2", columns.length > 1 && "sm:grid-cols-2", columns.length > 2 && "lg:grid-cols-3")}>
          {columns.map((col) => (
            <section key={col.c} className="min-w-0 rounded-control bg-sunk p-1" data-column={col.c}>
              <h4 className="flex items-center gap-1.5 px-2 py-1 text-[12px] font-medium text-muted">
                <StateIcon category={col.c} />
                {t(CATEGORY_NAME[col.c])}
                <span className="tabular-nums">{col.issues.length}</span>
              </h4>
              {col.issues.map((i) => (
                <IssueLink key={i.key} issue={i} compact linked={linked} />
              ))}
            </section>
          ))}
        </div>
      ) : (
        <div role="list">
          {issues.map((i) => (
            <div role="listitem" key={i.key}>
              <IssueLink issue={i} linked={linked} />
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
