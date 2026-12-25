import { trackerHome } from "@/graph/repos/tracker";
import { trackerIssues } from "@/graph/repos/tracker-issues";
import type { Home, Issue, Project } from "@/repos/tracker/api";
import { gp } from "@/repos/paths";
import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { setCssVar } from "@/lib/utils";
import { Columns3 } from "@keyline-icons/react";
import { DeskCard, DeskEmpty, DeskLoading, DeskRow } from "./desk-card";
import { useLoaded } from "./load";

interface Board {
  project: Project;
  issues: Issue[];
}

/* The open issues given to the person in LosOS Repos's tracker, under the
 * board each is on, the most urgent first. */
export function MyBoards({ count }: { count: number }) {
  const t = useT();
  const boards = useLoaded(true, (signal) => assigned(signal, count), count);
  if (boards.state === "absent") return null;
  return (
    <DeskCard
      id="boards"
      icon={Columns3}
      title={t("home.desk.boards.title")}
      about={t("home.desk.boards.about")}
      more={gp("/issues")}
    >
      {boards.state === "loading" ? (
        <DeskLoading />
      ) : boards.value.length === 0 ? (
        <DeskEmpty text={t("home.desk.boards.none")} action={t("home.desk.boards.new")} href={gp("/issues?new=1")} />
      ) : (
        <div className="flex flex-col gap-1">
          {boards.value.map(({ project, issues }) => (
            <section key={project.id} aria-label={project.name}>
              <a
                href={gp(`/issues/p/${encodeURIComponent(project.key)}`)}
                className="flex items-center gap-2 px-3 pt-1.5 pb-0.5 text-[12px] font-semibold text-ink no-underline hover:text-accent"
              >
                <Dot colour={project.color} />
                {project.name}
              </a>
              <ul className="m-0 list-none p-0">
                {issues.map((issue) => (
                  <DeskRow
                    key={issue.id}
                    href={gp(`/issues/${encodeURIComponent(issue.key)}`)}
                    mark={<Dot colour={issue.state.color} />}
                    title={issue.title}
                    pin={{ kind: "issue", key: issue.key }}
                    name={issue.title}
                    side={issue.state.name}
                  />
                ))}
              </ul>
            </section>
          ))}
        </div>
      )}
    </DeskCard>
  );
}

/** A board's or a state's own colour, set through the CSSOM: the page's
 *  policy refuses a style attribute. */
function Dot({ colour }: { colour: string }) {
  const paint = React.useCallback((element: HTMLSpanElement | null) => setCssVar(element, "--dot", colour), [colour]);
  return <span ref={paint} className="size-2 shrink-0 rounded-full bg-[var(--dot,var(--color-accent))]" aria-hidden="true" />;
}

/** Up to `count` open issues assigned to the person, grouped by board. */
async function assigned(signal: AbortSignal, count: number): Promise<Board[]> {
  const [home, { issues }] = await Promise.all([
    trackerHome<Home>({ signal }),
    trackerIssues<{ issues: Issue[] }>({ assignee: "me", category: "active", sort: "priority" }, { signal }),
  ]);
  const boards = new Map<number, Board>();
  for (const issue of issues.slice(0, count)) {
    const project = home.projects.find((p) => p.id === issue.projectId);
    if (project === undefined) continue;
    const board = boards.get(project.id) ?? { project, issues: [] };
    board.issues.push(issue);
    boards.set(project.id, board);
  }
  return [...boards.values()];
}
