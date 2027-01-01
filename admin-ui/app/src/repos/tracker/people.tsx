import { PeopleGroup } from "@/components/people-group";
import { useT } from "@/lib/i18n-react";
import { useFaces } from "../store";
import type { Issue, IssueDetail } from "./api";
import { useNameOf } from "./store";

/* The groups of faces on LosOS Repos's issues. */

/** Everyone who has one of the issues a page lists. */
export function IssuePeople({ issues }: { issues: readonly Issue[] }) {
  const t = useT();
  const people = useNamed(issues.map((issue) => issue.assignee));
  return <PeopleGroup people={people} max={5} say={(names) => t("gitPulls.assigned", { names })} />;
}

/** The heading over an issue's timeline, with everyone who took part: who
 *  made the issue, who has it, and who commented on it or changed it. */
export function TimelineTitle({ issue }: { issue: IssueDetail }) {
  const t = useT();
  const people = useNamed([
    issue.creator,
    issue.assignee,
    ...issue.comments.map((comment) => comment.author),
    ...issue.activity.map((change) => change.actor),
  ]);
  return (
    <div className="flex min-h-6 items-center justify-between gap-2">
      <h3 className="text-[13px] font-medium">{t("tracker.activity.heading")}</h3>
      <PeopleGroup people={people} max={6} say={(names) => t("gitPeople.took", { names })} />
    </div>
  );
}

/** Each account once, as the face and name the other pages give it. */
function useNamed(logins: readonly (string | null)[]) {
  const faces = useFaces();
  const nameOf = useNameOf();
  const known = [...new Set(logins)].filter((login) => login !== null && login !== "") as string[];
  return known.map((login) => ({ ...faces(login), displayName: nameOf(login) }));
}
