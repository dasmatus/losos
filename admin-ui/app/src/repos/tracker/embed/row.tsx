/* One issue as a line in a board embed and in the picker's results: its
 * priority, key, state, title, labels and who has it, as the tracker's own
 * list draws them (list.tsx). */

import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { closed, type Issue, type Priority } from "../api";
import { Assignee, CATEGORY_NAME, LabelChip, PRIORITY_NAME, PriorityIcon, StateIcon } from "../parts";

export function IssueLine({ issue: i, compact = false }: { issue: Issue; compact?: boolean }) {
  const t = useT();
  return (
    <span className="flex min-w-0 flex-1 items-center gap-2" data-issue-key={i.key}>
      {!compact && <PriorityIcon priority={i.priority as Priority} label={t(PRIORITY_NAME[i.priority as Priority])} />}
      <span className="w-14 shrink-0 truncate font-mono text-[12px] text-muted">{i.key}</span>
      <StateIcon category={i.state.category} label={i.state.name || t(CATEGORY_NAME[i.state.category])} />
      <span className={cn("min-w-0 flex-1 truncate text-[13.5px]", closed(i.state.category) ? "text-muted" : "text-ink")}>{i.title}</span>
      {!compact &&
        i.labels.slice(0, 2).map((l) => (
          <span key={l.id} className="max-sm:hidden">
            <LabelChip label={l} />
          </span>
        ))}
      <Assignee login={i.assignee} />
    </span>
  );
}
