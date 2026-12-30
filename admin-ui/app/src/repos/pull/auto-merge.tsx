import * as React from "react";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon } from "@/lib/icon";
import { useLocale, useT } from "@/lib/i18n-react";
import { Check, ChevronDown, GitMerge } from "@keyline-icons/react";
import type { MergeStyle, Pull, Repo } from "../api";
import { whenFull } from "../format";
import { failed } from "../parts";
import { useFaces, useMe } from "../store";
import { talk, type AutoMerge } from "../talk-api";
import { ask } from "../questions";
import { useReadAside } from "../use-read";

type Props = { repo: Repo; pr: Pull; reload: () => void };

/* Having the box merge once nothing is in the way. The offer is there while
 * something is; once it is on, the row says who turned it on, with what it
 * waits for in the tooltip. */
export function AutoMergeRow({ repo, pr, reload }: Props) {
  const waits = useSomethingInTheWay(repo, pr);
  if (pr.auto_merge != null) return <TurnedOn repo={repo} pr={pr} reload={reload} auto={pr.auto_merge} />;
  if (!pr.can_merge || !waits) return null;
  return <TurnOn repo={repo} pr={pr} reload={reload} />;
}

/** Whether merging now is not possible, or a check has not passed. */
function useSomethingInTheWay(repo: Repo, pr: Pull): boolean {
  const o = repo.owner.login;
  const { sha } = pr.head;
  const checks = useReadAside(sha === null || !pr.can_merge ? null : ask.checks(o, repo.name, sha));
  const passed = (checks.data?.statuses ?? []).every((s) => s.state === "success");
  return !passed || !pr.mergeable || pr.reviewers.some((r) => r.state === "changes_requested" || r.previous === "changes_requested");
}

function styles(): { id: MergeStyle; label: MessageKey }[] {
  return [
    { id: "merge", label: "git.merge.style.merge" },
    { id: "squash", label: "git.merge.style.squash" },
    { id: "fast-forward", label: "git.merge.style.ff" },
  ];
}

function TurnOn({ repo, pr, reload }: Props) {
  const t = useT();
  const [busy, setBusy] = React.useState(false);
  const [drop, setDrop] = React.useState(true);
  const start = (style: MergeStyle) => {
    setBusy(true);
    talk
      .startAutoMerge(repo.owner.login, repo.name, pr.number, { style, head_commit_id: pr.head.sha, delete_branch: drop })
      .then(reload, (err: unknown) => {
        failed(t("git.merge.failed"), err);
        reload();
      })
      .finally(() => setBusy(false));
  };
  return (
    <DropdownMenu>
      <Hint text={t("gitTalk.auto.about")} focusable={false}>
        <span className="self-start">
          <DropdownMenuTrigger
            render={
              <Button size="sm" variant="secondary" disabled={busy} data-auto-merge="off">
                {t("gitTalk.auto.start")}
                <KeylineIcon icon={ChevronDown} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
              </Button>
            }
          />
        </span>
      </Hint>
      <DropdownMenuContent data-menu="auto-merge">
        <DropdownMenuLabel>{t("git.merge.style")}</DropdownMenuLabel>
        {styles().map((s) => (
          <DropdownMenuItem key={s.id} onClick={() => start(s.id)} data-style={s.id}>
            {t(s.label)}
          </DropdownMenuItem>
        ))}
        <DropdownMenuSeparator />
        <DropdownMenuItem closeOnClick={false} role="menuitemcheckbox" aria-checked={drop} onClick={() => setDrop(!drop)}>
          <span className="min-w-0 flex-1 truncate">{t("git.merge.deleteBranch", { branch: pr.head.ref })}</span>
          <KeylineIcon icon={Check} size={14} strokeWidth={1.5} color="currentColor" className={drop ? "" : "invisible"} aria-hidden="true" />
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function reason(waits: AutoMerge["waits_for"]): MessageKey {
  switch (waits) {
    case "draft":
      return "gitTalk.auto.waits.draft";
    case "conflict":
      return "gitTalk.auto.waits.conflict";
    case "behind":
      return "gitTalk.auto.waits.behind";
    case "changes":
      return "gitTalk.auto.waits.changes";
    case "checks":
      return "gitTalk.auto.waits.checks";
    case null:
      return "gitTalk.auto.waits.soon";
  }
}

function TurnedOn({ repo, pr, reload, auto }: Props & { auto: AutoMerge }) {
  useLocale(); // the date is written in it
  const t = useT();
  const me = useMe();
  const name = useFaces()(auto.user.login).displayName || auto.user.login;
  const [busy, setBusy] = React.useState(false);
  const writer = pr.permission === "write" || pr.permission === "admin";
  React.useEffect(() => {
    const id = window.setInterval(reload, 15_000);
    return () => window.clearInterval(id);
  }, [reload]);
  const stop = () => {
    setBusy(true);
    talk
      .stopAutoMerge(repo.owner.login, repo.name, pr.number)
      .then(reload, (err: unknown) => failed(t("git.merge.failed"), err))
      .finally(() => setBusy(false));
  };
  const how = styles().find((s) => s.id === auto.style)?.label ?? "git.merge.style.merge";
  return (
    <div className="flex flex-wrap items-center gap-2 text-[13px] text-ink" data-auto-merge="on">
      <KeylineIcon icon={GitMerge} size={16} strokeWidth={1.5} color="currentColor" className="shrink-0 text-accent" aria-hidden="true" />
      <Hint text={`${t(reason(auto.waits_for))} ${t(how)} · ${whenFull(auto.since)}`}>
        <span>{t("gitTalk.auto.on", { name })}</span>
      </Hint>
      {(writer || me?.login === auto.user.login) && (
        <Button size="sm" variant="secondary" className="ml-auto" disabled={busy} onClick={stop}>
          {t("gitTalk.auto.stop")}
        </Button>
      )}
    </div>
  );
}
