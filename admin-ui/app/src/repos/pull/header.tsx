import { Link } from "react-router-dom";
import { Hint } from "@/components/hint";
import { Badge } from "@/components/ui/badge";
import type { MessageKey } from "@/lib/i18n";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Laptop } from "@keyline-icons/react";
import type { Pull, Repo } from "../api";
import { Person } from "../parts";
import { gp } from "../paths";
import { useFaces } from "../store";
import { PullState } from "../pulls";
import { TitleEditor } from "./title-editor";

export type PullTab = "conversation" | "commits" | "files";

/* The title and number, then its state, branches, author and worktree,
 * then the three tabs. The title's tooltip says who merges how much. */
export function PullHeader({ repo, pr, reload, base, tab }: { repo: Repo; pr: Pull; reload: () => void; base: string; tab: PullTab }) {
  const t = useT();
  const author = useFaces()(pr.user.login).displayName || pr.user.login;
  const merges = t(pr.merged ? "git.pull.mergedLine" : "git.pull.wantsLine", { count: pr.ahead_by });
  const tabs: { id: PullTab; to: string; label: MessageKey; count: number | null }[] = [
    { id: "conversation", to: base, label: "git.pull.tab.conversation", count: pr.comments },
    { id: "commits", to: `${base}/commits`, label: "git.pull.tab.commits", count: pr.ahead_by },
    { id: "files", to: `${base}/files`, label: "git.pull.tab.files", count: pr.changed_files ?? null },
  ];
  return (
    <>
      <div className="flex flex-col gap-2">
        <TitleEditor repo={repo} pr={pr} reload={reload}>
          <Hint text={`#${pr.number} · ${author} ${merges} ${pr.base.ref} ${t("git.pull.fromLine")} ${pr.head.ref}`} side="bottom">
            <h2 className="self-start text-[19px] leading-tight font-semibold tracking-tight" data-pull-title>
              {pr.title} <span className="font-normal tabular-nums">#{pr.number}</span>
            </h2>
          </Hint>
        </TitleEditor>
        <div className="flex flex-wrap items-center gap-x-2.5 gap-y-1.5 text-[13px]">
          <PullState pull={pr} />
          <span className="inline-flex max-w-full min-w-0 flex-wrap items-center gap-1.5" data-branches>
            <code className="min-w-0 rounded-sm bg-sunk px-1.5 py-0.5 font-mono text-[12px] break-all text-ink">{pr.base.ref}</code>
            <span aria-hidden="true">←</span>
            <span className="sr-only">{t("git.pull.fromLine")}</span>
            <code className="min-w-0 rounded-sm bg-sunk px-1.5 py-0.5 font-mono text-[12px] break-all text-ink">{pr.head.ref}</code>
          </span>
          <Person login={pr.user.login} />
          {pr.worktree !== null && <WorktreeBadge worktree={pr.worktree} />}
        </div>
      </div>
      <nav className="flex items-center gap-1 border-b border-line" aria-label={t("git.pull.tabs")}>
        {tabs.map((x) => (
          <Link
            key={x.id}
            to={gp(x.to)}
            aria-current={tab === x.id ? "page" : undefined}
            className={cn(
              "-mb-px flex items-center gap-1.5 border-b-2 px-3 py-2 text-[13px] text-ink max-sm:px-1.5",
              tab === x.id ? "border-accent font-semibold" : "border-transparent font-medium hover:border-line",
            )}
          >
            {t(x.label)}
            {x.count !== null && <Badge variant="outline" className="px-1.5 py-0 text-[11px] text-ink">{x.count}</Badge>}
          </Link>
        ))}
      </nav>
    </>
  );
}

function WorktreeBadge({ worktree }: { worktree: NonNullable<Pull["worktree"]> }) {
  const t = useT();
  const where = worktree.computer === "" ? worktree.name : t("git.worktree.on", { name: worktree.name, computer: worktree.computer });
  return (
    <Hint text={t("git.worktree.badgeTitle", { owner: worktree.owner.login })}>
      <span className="inline-flex">
        <Badge variant="outline" className="text-ink" data-worktree-badge>
          <KeylineIcon icon={Laptop} size={12} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
          {where}
        </Badge>
      </span>
    </Hint>
  );
}
