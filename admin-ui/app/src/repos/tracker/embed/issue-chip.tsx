/* `<Issue id>` drawn live: the issue's state, key, title, labels and who
 * has it, as the tracker's own rows draw them (parts.tsx). One the reader
 * may not see shows its key and "Not available" and nothing else. */

import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { issueKey } from "@/mdx/tracker-embed";
import { tracker } from "../api";
import { Assignee, CATEGORY_NAME, LabelChip, StateIcon } from "../parts";
import { Reach, reachOf, useLive } from "./live";

/** `linked` is off in the editor, where a click selects the issue. */
export function IssueChip({ id, linked }: { id: string; linked: boolean }) {
  const t = useT();
  const key = issueKey(id);
  const live = useLive((signal) => (key === null ? Promise.reject(new Error("key")) : tracker.issue(key, signal)), key ?? "");
  const reach = key === null ? Reach.Hidden : reachOf(live);
  const issue = reach === Reach.Shown ? live.data : null;
  return (
    <a
      href={key === null || !linked ? undefined : `/repos/issues/${key}`}
      target="_blank"
      rel="noopener noreferrer"
      className={cn(
        "inline-flex max-w-full items-center gap-1.5 rounded-control border border-line bg-surface px-2 py-0.5 align-middle text-[0.9em] leading-snug text-ink no-underline",
        reach !== Reach.Shown && "text-muted",
      )}
      data-issue-chip={reach}
      data-issue={key ?? id}
    >
      {issue !== null && <StateIcon category={issue.state.category} label={`${issue.state.name} (${t(CATEGORY_NAME[issue.state.category])})`} />}
      <span className="shrink-0 font-mono text-[0.85em] text-muted">{key ?? id}</span>
      {issue !== null ? (
        <>
          <span className={cn("min-w-0 truncate font-medium", (issue.state.category === "done" || issue.state.category === "canceled") && "line-through decoration-faint")}>
            {issue.title}
          </span>
          {issue.labels.slice(0, 3).map((l) => (
            <LabelChip key={l.id} label={l} />
          ))}
          {issue.assignee !== null && <Assignee login={issue.assignee} />}
        </>
      ) : (
        <span>{t(reach === Reach.Loading ? "office.embed.loading" : reach === Reach.Down ? "office.embed.down" : "office.embed.hidden")}</span>
      )}
    </a>
  );
}
