import * as React from "react";
import { useNavigate, useSearchParams } from "react-router-dom";
import { Hint } from "@/components/hint";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";
import { Empty, EmptyHeader, EmptyTitle } from "@/components/ui/empty";
import { SearchInput } from "@/components/ui/search-input";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Plus } from "@keyline-icons/react";
import type { Repo } from "../api";
import { ErrorAlert, RepoHeader } from "../parts";
import { gp } from "../paths";
import { useAtOnce } from "../at-once";
import { ask } from "../questions";
import { useFaces } from "../store";
import { useRead, useReadCard } from "../use-read";
import type { ListedPull, PullsState } from "./api";
import { applied, narrowed, readAsked, withValue } from "./asked";
import { PickedChips, PullFilters } from "./filters";
import { PullRow } from "./row";

/* A repository's pull requests, open or closed. What is searched, picked
 * and sorted by is in the address, so a link and Back keep it. */

/** How many rows are drawn at first, and with each "Show more". */
function step(): number {
  return 50;
}

export function PullList({ repo }: { repo: Repo }) {
  const t = useT();
  const faces = useFaces();
  const [params, setParams] = useSearchParams();
  const state: PullsState = params.get("state") === "closed" ? "closed" : "open";
  const asked = readAsked(params);
  const o = repo.owner.login;
  const pulls = useRead(ask.pulls(o, repo.name, state));
  const counts = useReadCard(ask.pullCounts(o, repo.name));
  const [picked, pick] = useAtOnce<PullsState>(state, (next) => setParams((p) => withValue(p, "state", next === "closed" ? next : "")));
  const change = (next: (params: URLSearchParams) => URLSearchParams) => setParams(next);
  const shown = applied(pulls.data ?? [], asked, (login) => faces(login).displayName);
  const count = (which: PullsState) => counts !== null && <span className="tabular-nums">{counts[which]}</span>;
  return (
    <div className="flex flex-col gap-4">
      <RepoHeader repo={repo} />
      <div className="flex flex-wrap items-center gap-3">
        <ToggleGroup value={picked} onValueChange={(v) => pick(v === "closed" ? "closed" : "open")} aria-label={t("git.pulls.which")}>
          <ToggleGroupItem value="open">
            {t("git.pulls.open")} {count("open")}
          </ToggleGroupItem>
          <ToggleGroupItem value="closed">
            {t("git.pulls.closed")} {count("closed")}
          </ToggleGroupItem>
        </ToggleGroup>
        <SearchBox key={asked.q} value={asked.q} onSearch={(q) => change((p) => withValue(p, "q", q.trim()))} />
        <NewPull repo={repo} />
      </div>
      <PickedChips asked={asked} onChange={change} />
      {pulls.data === null ? (
        <ErrorAlert error={pulls.error} />
      ) : pulls.data.length === 0 && !narrowed(asked) ? (
        <None state={state} />
      ) : (
        <Card data-pulls>
          <div className="flex justify-end border-b border-line px-2 py-1.5 max-sm:justify-start">
            <PullFilters pulls={pulls.data} asked={asked} onChange={change} />
          </div>
          <Rows key={params.toString()} pulls={shown} base={`/${o}/${repo.name}`} />
        </Card>
      )}
    </div>
  );
}

/** Searches on Enter, as the issue tracker's box does; emptied, at once. */
function SearchBox({ value, onSearch }: { value: string; onSearch: (q: string) => void }) {
  const t = useT();
  const [text, setText] = React.useState(value);
  return (
    <form
      role="search"
      className="w-full sm:w-72"
      onSubmit={(e) => {
        e.preventDefault();
        if (text !== value) onSearch(text);
      }}
    >
      <SearchInput
        value={text}
        onChange={(e) => {
          setText(e.target.value);
          if (e.target.value === "" && value !== "") onSearch("");
        }}
        placeholder={t("gitPulls.search")}
        aria-label={t("gitPulls.search")}
      />
    </form>
  );
}

function NewPull({ repo }: { repo: Repo }) {
  const t = useT();
  const navigate = useNavigate();
  if (!repo.permissions.push || repo.empty) return null;
  return (
    <Button size="sm" className="ml-auto" onClick={() => navigate(gp(`/${repo.owner.login}/${repo.name}/compare`))}>
      <KeylineIcon icon={Plus} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      {t("git.pulls.new")}
    </Button>
  );
}

function Rows({ pulls, base }: { pulls: readonly ListedPull[]; base: string }) {
  const t = useT();
  const [many, setMany] = React.useState(step());
  if (pulls.length === 0) {
    return (
      <Empty className="min-h-40">
        <EmptyHeader>
          <EmptyTitle>{t("gitPulls.noMatch")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }
  const left = Math.min(step(), pulls.length - many);
  return (
    <>
      <ul aria-label={t("gitPulls.list")}>
        {pulls.slice(0, many).map((p) => (
          <PullRow key={p.number} pull={p} base={base} />
        ))}
      </ul>
      {left > 0 && (
        <div className="flex justify-center border-t border-hair p-2">
          <Button variant="ghost" size="sm" onClick={() => setMany(many + step())} data-more>
            {t("gitPulls.more", { count: left })}
          </Button>
        </div>
      )}
    </>
  );
}

function None({ state }: { state: PullsState }) {
  const t = useT();
  return (
    <Empty className="min-h-56">
      <EmptyHeader>
        <EmptyTitle>
          <Hint text={t("git.pulls.noneBody")}>
            <span>{t(state === "open" ? "git.pulls.noneOpen" : "git.pulls.noneClosed")}</span>
          </Hint>
        </EmptyTitle>
      </EmptyHeader>
    </Empty>
  );
}
