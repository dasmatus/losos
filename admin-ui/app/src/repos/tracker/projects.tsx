import * as React from "react";
import { Link, useNavigate } from "react-router-dom";
import { gp } from "../paths";
import { KeylineIcon } from "@/lib/icon";

import { Button } from "@/components/ui/button";
import { Badge } from "@/components/ui/badge";
import { Card } from "@/components/ui/card";
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty";
import { Field, FieldLabel } from "@/components/ui/field";
import { Input } from "@/components/ui/input";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { ErrorAlert, failed, Loading, PageTitle } from "../parts";
import { useLoad } from "../store";
import { closed, tracker, type Project } from "./api";
import { addDays, cycleName, shortDay } from "./parts";
import { useTracker } from "./store";
import { Repeat } from "@keyline-icons/react";

export { NewProject } from "./new-project";

/* A project's cycles: stretches of time with the
 * issues meant for each and how far along they are. */

export function CyclesView({ project }: { project: Project }) {
  const t = useT();
  const { home, reloadHome } = useTracker();
  const today = home?.today ?? "";
  const issues = useLoad((signal) => tracker.issues({ project: [project.key] }, signal), [project.key]);
  const write = project.permission === "write" || project.permission === "admin";
  const last = [...project.cycles].sort((a, b) => b.ends.localeCompare(a.ends))[0];
  const nextStart = last !== undefined && last.ends >= today ? addDays(last.ends, 1) : today;
  const [starts, setStarts] = React.useState(nextStart);
  const [ends, setEnds] = React.useState(addDays(nextStart, 13));
  const [name, setName] = React.useState("");
  const [adding, setAdding] = React.useState(false);
  const cycles = [...project.cycles].sort((a, b) => b.starts.localeCompare(a.starts));

  const add = async () => {
    try {
      await tracker.addCycle(project.key, { name: name.trim(), starts, ends });
      setAdding(false);
      setName("");
      reloadHome();
    } catch (e) {
      failed(t("tracker.error.change"), e);
    }
  };

  return (
    <div className="flex flex-col gap-3" data-cycles>
      <div className="flex flex-wrap items-center gap-3">
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <PageTitle className="flex items-center gap-2">
            <span className="rounded-control bg-sunk px-1.5 py-0.5 font-mono text-[12px] font-medium text-muted">{project.key}</span>
            {t("tracker.project.cyclesOf", { name: project.name })}
          </PageTitle>
          <ProjectTabs project={project} tab="cycles" cycle={undefined} />
        </div>
        {write && !adding && <Button onClick={() => setAdding(true)}>{t("tracker.cycle.new")}</Button>}
      </div>
      {adding && (
        <Card className="animate-rise p-4">
          <form
            className="flex flex-wrap items-end gap-3"
            onSubmit={(e) => {
              e.preventDefault();
              void add();
            }}
          >
            <Field className="w-48">
              <FieldLabel>{t("tracker.cycle.name")}</FieldLabel>
              <Input value={name} onChange={(e) => setName(e.target.value)} placeholder={t("tracker.cycle.numbered", { n: project.cycles.length + 1 })} />
            </Field>
            <Field className="w-40">
              <FieldLabel>{t("tracker.cycle.starts")}</FieldLabel>
              <Input type="date" value={starts} onChange={(e) => setStarts(e.target.value)} />
            </Field>
            <Field className="w-40">
              <FieldLabel>{t("tracker.cycle.ends")}</FieldLabel>
              <Input type="date" value={ends} min={starts} onChange={(e) => setEnds(e.target.value)} />
            </Field>
            <Button type="submit" disabled={ends < starts}>
              {t("tracker.cycle.make")}
            </Button>
            <Button type="button" variant="ghost" onClick={() => setAdding(false)}>
              {t("git.cancel")}
            </Button>
          </form>
        </Card>
      )}
      {issues.error !== null && <ErrorAlert error={issues.error} />}
      {issues.data === null && issues.error === null && <Loading rows={3} />}
      {issues.data !== null && cycles.length === 0 && (
        <Empty>
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <KeylineIcon icon={Repeat} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            </EmptyMedia>
            <EmptyTitle>{t("tracker.cycle.emptyTitle")}</EmptyTitle>
            <EmptyDescription>{t("tracker.cycle.emptyBody")}</EmptyDescription>
          </EmptyHeader>
        </Empty>
      )}
      {issues.data !== null && (
        <ul className="flex flex-col gap-2">
          {cycles.map((c) => {
            const mine = (issues.data ?? []).filter((i) => i.cycleId === c.id);
            const done = mine.filter((i) => closed(i.state.category)).length;
            const points = mine.reduce((n, i) => n + (i.estimate ?? 0), 0);
            const now = c.starts <= today && today <= c.ends;
            const share = mine.length === 0 ? 0 : done / mine.length;
            return (
              <li key={c.id}>
                <Link
                  to={gp(`/issues/p/${project.key}?cycle=${c.id}`)}
                  className={cn("flex flex-wrap items-center gap-3 rounded-card border bg-surface px-4 py-3 shadow-card transition-[border-color] duration-150 hover:border-faint", now ? "border-accent/50" : "border-line")}
                  data-cycle={c.number}
                >
                  <span className="flex min-w-0 flex-1 flex-col">
                    <span className="flex items-center gap-2 text-[14px] font-medium">
                      {cycleName(c, t)}
                      {now && <span className="rounded-full bg-accent-wash px-2 text-[11.5px] text-accent">{t("tracker.cycle.now")}</span>}
                    </span>
                    <span className="text-[12.5px] text-muted tabular-nums">
                      {shortDay(c.starts)} – {shortDay(c.ends)}
                      {points > 0 && ` · ${t("tracker.estimate.points", { count: points })}`}
                    </span>
                  </span>
                  <span className="flex items-center gap-2 text-[12.5px] text-muted tabular-nums">
                    {t("tracker.cycle.progress", { done, all: mine.length })}
                    <span className="h-1.5 w-28 overflow-hidden rounded-full bg-sunk" aria-hidden="true">
                      <span className="block h-full origin-left rounded-full bg-accent" style={{ transform: `scaleX(${share})` }} />
                    </span>
                  </span>
                </Link>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}

export function ProjectTabs({ project, tab, cycle }: { project: Project; tab: "issues" | "backlog" | "cycles"; cycle: number | undefined }) {
  const t = useT();
  const navigate = useNavigate();
  return (
    <div className="flex flex-wrap items-center gap-1 text-[13px]">
      {(
        [
          ["issues", `/issues/p/${project.key}`, "tracker.project.issues"],
          ["backlog", `/issues/p/${project.key}/backlog`, "tracker.project.backlog"],
          ["cycles", `/issues/p/${project.key}/cycles`, "tracker.project.cycles"],
        ] as const
      ).map(([id, to, label]) => (
        <Button key={id} variant={tab === id ? "secondary" : "ghost"} size="xs" onClick={() => navigate(gp(to))} aria-current={tab === id ? "page" : undefined}>
          {t(label)}
        </Button>
      ))}
      {cycle !== undefined && (
        <Button variant="ghost" size="xs" onClick={() => navigate(gp(`/issues/p/${project.key}?cycle=${cycle}`))}>
          {t("tracker.cycle.current")}
        </Button>
      )}
      {project.repos.map((r) => (
        <Link key={`${r.owner}/${r.name}`} to={gp(`/${r.owner}/${r.name}`)} className="rounded-full">
          <Badge variant="outline" className="py-0 text-[11.5px] hover:border-faint">
            {r.owner}/{r.name}
          </Badge>
        </Link>
      ))}
    </div>
  );
}
