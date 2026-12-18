/* What Insert › Issue and Insert › Issue board open: search the issues the
 * person may see, narrow them by project, state, person and label, and add
 * one issue (`<Issue id />`) or the whole filtered set (`<Board … />`),
 * each written as a self-closing element. */

import * as React from "react";
import { Button } from "@/components/ui/button";
import { Dialog, DialogBody, DialogFooter, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select";
import { useT } from "@/lib/i18n-react";
import { boardFilter, boardProps, type BoardChoice, type BoardProps } from "@/mdx/tracker-embed";
import { tracker } from "../api";
import { useLoad } from "../../store";
import { Filters } from "./filters";
import { IssueLine } from "./row";

export type Picked = { kind: "issue"; id: string } | { kind: "board"; props: BoardProps };

export function Picker({ kind, start, onPick, onClose }: { kind: "issue" | "board"; start: BoardChoice; onPick: (p: Picked) => void; onClose: () => void }) {
  const t = useT();
  const titleId = React.useId();
  const [choice, setChoice] = React.useState(start);
  const [q, setQ] = React.useState(start.q);
  React.useEffect(() => {
    const timer = window.setTimeout(() => setChoice((c) => (c.q === q ? c : { ...c, q })), 200);
    return () => window.clearTimeout(timer);
  }, [q]);
  const home = useLoad((signal) => tracker.home(signal), []);
  const filter = { ...boardFilter(boardProps(choice)), limit: kind === "issue" ? 20 : 200 };
  const found = useLoad((signal) => (home.data === null ? Promise.resolve(null) : tracker.issues(filter, signal)), [JSON.stringify(filter), home.data !== null]);
  const issues = found.data ?? [];
  const addBoard = () => onPick({ kind: "board", props: boardProps({ ...choice, q }) });
  return (
    <Dialog open onOpenChange={(o) => !o && onClose()} labelledBy={titleId} dialogClassName="w-[min(40rem,calc(100vw-2rem))]" data-testid="tracker-picker" data-kind={kind}>
      <DialogHeader>
        <DialogTitle id={titleId}>{t(kind === "issue" ? "office.picker.issueTitle" : "office.picker.boardTitle")}</DialogTitle>
      </DialogHeader>
      <DialogBody className="flex flex-col gap-2">
        {home.error !== null ? (
          <div role="alert">{t("office.picker.noRepos")}</div>
        ) : (
          <>
            <Input
              autoFocus
              type="search"
              value={q}
              placeholder={t("office.picker.search")}
              aria-label={t("office.picker.search")}
              data-testid="tracker-picker-search"
              onChange={(e) => setQ(e.target.value)}
              onKeyDown={(e) => {
                if (e.key !== "Enter") return;
                e.preventDefault();
                if (kind === "board") addBoard();
                else if (issues[0] !== undefined) onPick({ kind: "issue", id: issues[0].key });
              }}
            />
            {home.data !== null && <Filters home={home.data} choice={choice} onChange={setChoice} />}
            {kind === "board" && (
              <div className="grid grid-cols-2 gap-2">
                <NativeSelect className="w-full [&_select]:h-8" aria-label={t("office.picker.layout")} value={choice.layout} data-filter="layout" onChange={(e) => setChoice({ ...choice, layout: e.target.value === "board" ? "board" : "list" })}>
                  <NativeSelectOption value="list">{`${t("office.picker.layout")}: ${t("office.picker.list")}`}</NativeSelectOption>
                  <NativeSelectOption value="board">{`${t("office.picker.layout")}: ${t("office.picker.columns")}`}</NativeSelectOption>
                </NativeSelect>
                <Input className="h-8" value={choice.title} placeholder={t("office.picker.title")} aria-label={t("office.picker.title")} data-filter="title" onChange={(e) => setChoice({ ...choice, title: e.target.value })} />
              </div>
            )}
            <div className="flex items-center justify-between pt-1 text-[12px] text-muted" aria-live="polite" data-testid="tracker-picker-count">
              {found.data !== null && (issues.length === 0 ? t("office.picker.none") : t("office.picker.matches", { count: issues.length }))}
            </div>
            <div role="listbox" aria-label={t("office.picker.search")} className="max-h-72 overflow-y-auto rounded-control border border-hair">
              {issues.slice(0, kind === "issue" ? 20 : 8).map((i) => (
                <button
                  key={i.key}
                  type="button"
                  role="option"
                  aria-selected={false}
                  disabled={kind === "board"}
                  className="flex w-full items-center px-2 py-1.5 text-left hover:bg-sunk disabled:hover:bg-transparent"
                  onClick={() => onPick({ kind: "issue", id: i.key })}
                >
                  <IssueLine issue={i} />
                </button>
              ))}
            </div>
          </>
        )}
      </DialogBody>
      <DialogFooter>
        <Button variant="ghost" onClick={onClose}>
          {t("office.picker.cancel")}
        </Button>
        {kind === "board" && (
          <Button onClick={addBoard} disabled={home.data === null} data-testid="tracker-picker-add">
            {t("office.picker.insert")}
          </Button>
        )}
      </DialogFooter>
    </Dialog>
  );
}
