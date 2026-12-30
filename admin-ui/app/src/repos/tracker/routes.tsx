import * as React from "react";
import { Navigate, Route, Routes, useParams } from "react-router-dom";
import { Empty, EmptyDescription, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { useT } from "@/lib/i18n-react";
import { ErrorAlert } from "../parts";
import { gp } from "../paths";
import { ask } from "../questions";
import { useVisitor } from "../store";
import { useRead } from "../use-read";
import { InboxScreen } from "./inbox";
import { NewProject } from "./new-project";
import { CyclesView } from "./projects";
import { ScopeScreen } from "./screen";
import { TrackerContext, useTracker } from "./store";

/* The issues' pages, by address. None is drawn before the projects are
 * known, so every page under here has them (`home`). */

export function IssuesRoot() {
  const t = useT();
  if (useVisitor()) {
    return (
      <Empty className="mt-10">
        <EmptyHeader>
          <EmptyTitle>{t("tracker.visitor.title")}</EmptyTitle>
          <EmptyDescription>{t("tracker.visitor.body")}</EmptyDescription>
        </EmptyHeader>
      </Empty>
    );
  }
  return (
    <WithHome>
      <Routes>
        <Route index element={<ScopeScreen scope={{ kind: "mine" }} />} />
        <Route path="inbox" element={<InboxScreen />} />
        <Route path="all" element={<ScopeScreen scope={{ kind: "all" }} />} />
        <Route path="views/:id" element={<ViewRoute />} />
        <Route path="p/:key" element={<ProjectRoute tab="issues" />} />
        <Route path="p/:key/backlog" element={<ProjectRoute tab="backlog" />} />
        <Route path="p/:key/cycles" element={<ProjectRoute tab="cycles" />} />
        <Route path="new-project" element={<NewProject />} />
        <Route path=":key" element={<IssueRoute />} />
      </Routes>
    </WithHome>
  );
}

function WithHome({ children }: { children: React.ReactNode }) {
  const { data, error, reload } = useRead(ask.home());
  const value = React.useMemo(() => ({ home: data, reloadHome: reload }), [data, reload]);
  if (data === null) return <ErrorAlert error={error} />;
  return <TrackerContext.Provider value={value}>{children}</TrackerContext.Provider>;
}

function ProjectRoute({ tab }: { tab: "issues" | "backlog" | "cycles" }) {
  const t = useT();
  const { key = "" } = useParams();
  const project = useTracker().home?.projects.find((p) => p.key === key.toUpperCase());
  if (project === undefined) {
    return (
      <Empty className="mt-10">
        <EmptyHeader>
          <EmptyTitle>{t("tracker.project.missing")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }
  if (tab === "cycles") return <CyclesView project={project} />;
  return <ScopeScreen key={`${project.key}-${tab}`} scope={{ kind: "project", project, backlog: tab === "backlog" }} />;
}

function ViewRoute() {
  const { id = "" } = useParams();
  const view = useTracker().home?.views.find((v) => String(v.id) === id);
  return view === undefined ? <MyIssues /> : <ScopeScreen key={view.id} scope={{ kind: "view", view }} />;
}

/** /issues/LOS-12: its project's list with it open. */
function IssueRoute() {
  const key = (useParams()["key"] ?? "").toUpperCase();
  const project = useTracker().home?.projects.find((p) => p.key === key.split("-")[0]);
  return project === undefined ? <MyIssues /> : <ProjectAt projectKey={project.key} open={key} />;
}

/** A repository's issues, which are its project's. */
export function RepoProject({ projectKey }: { projectKey: string }) {
  return (
    <WithHome>
      <ProjectAt projectKey={projectKey} open={null} />
    </WithHome>
  );
}

/* An address that stands for another draws the page it leads to itself, so
 * there is no empty page while the address changes. */

function MyIssues() {
  return (
    <>
      <Navigate to={gp("/issues")} replace />
      <ScopeScreen scope={{ kind: "mine" }} />
    </>
  );
}

function ProjectAt({ projectKey, open }: { projectKey: string; open: string | null }) {
  const query = open === null ? "" : `?open=${encodeURIComponent(open)}`;
  return (
    <>
      <Navigate to={gp(`/issues/p/${projectKey}${query}`)} replace />
      <ScopeScreen scope={{ kind: "project", project: { key: projectKey }, backlog: false }} asked={open} />
    </>
  );
}
