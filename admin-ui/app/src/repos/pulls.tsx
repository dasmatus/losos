import { Link, useNavigate, useSearchParams } from "react-router-dom";
import { KeylineIcon } from "@/lib/icon";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Hint } from "@/components/hint";
import { Empty, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { Table, TableBody, TableCell, TableRow } from "@/components/ui/table";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useT } from "@/lib/i18n-react";
import type { Issue, Repo } from "./api";
import { useAtOnce } from "./at-once";
import { when, whenFull } from "./format";
import { ErrorAlert, Person, RepoHeader, WithRepo } from "./parts";
import { ask } from "./questions";
import { useRead } from "./use-read";
import { gp } from "./paths";
import { Plus } from "@keyline-icons/react";

/* A repository's pull requests, open or closed. A row is its title, state
 * and author; the number, age and branches are the title's tooltip. */

function pullMeta(p: Issue, opened: string, full: string): string {
  const head = p.pull_request?.head;
  const branches = head === null || head === undefined ? "" : ` · ${head} → ${p.pull_request?.base ?? ""}`;
  return `#${p.number} · ${opened} (${full})${branches}`;
}

export function PullsView() {
  return <WithRepo>{(repo) => <Pulls repo={repo} />}</WithRepo>;
}

export function PullState({ pull }: { pull: Pick<Issue, "state" | "pull_request"> & { merged?: boolean } }) {
  const t = useT();
  const merged = pull.merged ?? pull.pull_request?.merged ?? false;
  if (merged) return <Badge variant="local">{t("git.pull.merged")}</Badge>;
  if (pull.state === "closed") return <Badge variant="neutral">{t("git.pull.closed")}</Badge>;
  return <Badge variant="ok">{t("git.pull.open")}</Badge>;
}

function Pulls({ repo }: { repo: Repo }) {
  const t = useT();
  const navigate = useNavigate();
  const [params, setParams] = useSearchParams();
  const state = params.get("state") === "closed" ? "closed" : "open";
  const o = repo.owner.login;
  const base = `/${o}/${repo.name}`;
  const [shown, show] = useAtOnce(state, (next) => setParams(next === "closed" ? { state: "closed" } : {}));
  const pulls = useRead(ask.pulls(o, repo.name, state));

  return (
    <div className="flex flex-col gap-4">
      <RepoHeader repo={repo} />
      <div className="flex flex-wrap items-center gap-3">
        <ToggleGroup
          value={shown}
          onValueChange={(v) => show(v === "closed" ? "closed" : "open")}
          aria-label={t("git.pulls.which")}
        >
          <ToggleGroupItem value="open">{t("git.pulls.open")}</ToggleGroupItem>
          <ToggleGroupItem value="closed">{t("git.pulls.closed")}</ToggleGroupItem>
        </ToggleGroup>
        {repo.permissions.push && !repo.empty && (
          <Button size="sm" className="ml-auto" onClick={() => navigate(gp(`${base}/compare`))}>
            <KeylineIcon icon={Plus} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
            {t("git.pulls.new")}
          </Button>
        )}
      </div>
      {pulls.data === null ? (
        <ErrorAlert error={pulls.error} />
      ) : pulls.data.length === 0 ? (
        <Empty className="min-h-56">
          <EmptyHeader>
            <EmptyTitle>
              <Hint text={t("git.pulls.noneBody")}>
                <span>{t(state === "open" ? "git.pulls.noneOpen" : "git.pulls.noneClosed")}</span>
              </Hint>
            </EmptyTitle>
          </EmptyHeader>
        </Empty>
      ) : (
        <Table data-pulls>
          <TableBody>
            {pulls.data.map((p) => (
              <TableRow key={p.number}>
                <TableCell>
                  <span className="flex min-w-0 flex-wrap items-center gap-2 py-0.5">
                    <Hint text={pullMeta(p, t("git.pulls.opened", { when: when(p.created_at) }), whenFull(p.created_at))} focusable={false}>
                      <Link to={gp(`${base}/pulls/${p.number}`)} className="truncate font-medium text-ink hover:underline">
                        {p.title}
                      </Link>
                    </Hint>
                    <PullState pull={p} />
                    <Person login={p.user.login} />
                  </span>
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
      )}
    </div>
  );
}
