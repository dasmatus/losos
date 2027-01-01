import * as React from "react";
import { Link } from "react-router-dom";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Check, CircleCheck, Plus } from "@keyline-icons/react";
import type { Pull, Repo } from "../api";
import { failed, Person } from "../parts";
import { gp } from "../paths";
import { ask, asksReviewers } from "../questions";
import { talk } from "../talk-api";
import { LabelChip, LabelMenu } from "../tracker/parts";
import { useReadAside, useReadCard } from "../use-read";

/* Beside the conversation, under the reviewers: who the pull request is
 * given to, its labels, and the issues it finishes. A part with nothing in
 * it is there only for people who may fill it. */

type Props = { repo: Repo; pr: Pull; reload: () => void };

function Part({ title, name, action, children }: { title: string; name: string; action?: React.ReactNode; children?: React.ReactNode }) {
  return (
    <section className="flex flex-col gap-2.5" data-side={name}>
      <div className="flex min-h-6 items-center justify-between gap-2">
        <h3 className="text-[13px] font-semibold">{title}</h3>
        {action}
      </div>
      {children}
    </section>
  );
}

function addButton(label: string): React.ReactElement {
  return (
    <Button variant="ghost" size="icon-xs" className="text-ink" aria-label={label}>
      <KeylineIcon icon={Plus} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
    </Button>
  );
}

/** A list the person changes one name at a time. It shows the change at
 *  once, and what the box says when that comes back. */
function useNames(kept: readonly string[], save: (names: string[]) => Promise<unknown>, reload: () => void) {
  const t = useT();
  const [wanted, setWanted] = React.useState<readonly string[] | null>(null);
  const key = kept.join("\n");
  React.useEffect(() => setWanted(null), [key]);
  const names = wanted ?? kept;
  const has = (name: string) => names.some((n) => n.toLowerCase() === name.toLowerCase());
  const toggle = (name: string, on: boolean) => {
    const rest = names.filter((n) => n.toLowerCase() !== name.toLowerCase());
    const next = on ? [...rest, name] : rest;
    setWanted(next);
    save(next).then(reload, (err: unknown) => {
      setWanted(null);
      failed(t("gitTalk.saveFailed"), err);
    });
  };
  return { names, has, toggle };
}

export function Labels({ repo, pr, reload }: Props) {
  const t = useT();
  const o = repo.owner.login;
  const mine = pr.labels ?? [];
  const [open, setOpen] = React.useState(false);
  const all = useReadAside(open ? ask.labels(o, repo.name) : null);
  const kept = mine.map((l) => l.name);
  const { names, toggle } = useNames(kept, (next) => talk.setLabels(o, repo.name, pr.number, next), reload);
  const known = [...mine, ...(all.data ?? [])];
  const drawn = names.map((name) => known.find((l) => l.name === name) ?? { id: 0, name, color: "", description: "" });
  if (!asksReviewers(pr) && names.length === 0) return null;
  const menu = (
    <LabelMenu open={open} onOpenChange={setOpen} labels={all.data ?? mine} current={names} onToggle={toggle} trigger={addButton(t("tracker.labels.add"))} />
  );
  return (
    <Part title={t("gitTalk.labels")} name="labels" action={asksReviewers(pr) ? menu : undefined}>
      {drawn.length > 0 && (
        <div className="flex flex-wrap gap-1.5">
          {drawn.map((label) => (
            <LabelChip key={label.name} label={label} />
          ))}
        </div>
      )}
    </Part>
  );
}

export function Assignees({ repo, pr, reload }: Props) {
  const t = useT();
  const o = repo.owner.login;
  const writer = asksReviewers(pr);
  const kept = (pr.assignees ?? []).map((a) => a.login);
  const people = useReadCard(ask.reviewers(o, repo.name, writer));
  const { names, has, toggle } = useNames(kept, (next) => talk.setAssignees(o, repo.name, pr.number, next), reload);
  if (!writer && names.length === 0) return null;
  const choices = [...new Set([o, pr.user.login, ...(people ?? []).map((p) => p.login), ...kept])];
  const menu = (
    <DropdownMenu>
      <DropdownMenuTrigger render={addButton(t("gitTalk.assignees.add"))} />
      <DropdownMenuContent data-menu="assignees" align="end" className="max-h-80 overflow-y-auto">
        {choices.map((login) => (
          <DropdownMenuItem key={login} closeOnClick={false} onClick={() => toggle(login, !has(login))} data-login={login}>
            <Person login={login} plain className="min-w-0 flex-1" />
            <KeylineIcon icon={Check} size={14} strokeWidth={1.5} color="currentColor" className={has(login) ? "" : "invisible"} aria-hidden="true" />
          </DropdownMenuItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
  return (
    <Part title={t("gitTalk.assignees")} name="assignees" action={writer ? menu : undefined}>
      {names.length > 0 && (
        <ul className="flex flex-col gap-2 text-[13px]">
          {names.map((login) => (
            <li key={login}>
              <Person login={login} />
            </li>
          ))}
        </ul>
      )}
    </Part>
  );
}

export function Closes({ pr }: { pr: Pull }) {
  const t = useT();
  const closes = pr.closes ?? [];
  if (closes.length === 0) return null;
  return (
    <Part title={t(pr.merged ? "gitTalk.closed" : "gitTalk.closes")} name="closes">
      <ul className="flex flex-col gap-1.5 text-[13px]">
        {closes.map((issue) => (
          <li key={issue.key} className="flex min-w-0 items-center gap-1.5">
            <Hint text={issue.title} focusable={false}>
              <Link to={gp(`/issues/${issue.key}`)} className="flex min-w-0 gap-1.5 text-ink hover:underline">
                <span className="shrink-0 font-medium text-accent">{issue.key}</span>
                <span className="truncate">{issue.title}</span>
              </Link>
            </Hint>
            {issue.closed && (
              <KeylineIcon icon={CircleCheck} size={14} strokeWidth={1.5} color="currentColor" className="shrink-0 text-ok" aria-hidden="true" />
            )}
          </li>
        ))}
      </ul>
    </Part>
  );
}
