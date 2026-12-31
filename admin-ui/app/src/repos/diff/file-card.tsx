import * as React from "react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { codeColours } from "@/components/ui/code-colours";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";
import type { Hint } from "@/language-servers/protocol";
import { ArrowDown, ArrowRight } from "@keyline-icons/react";
import { withHints } from "../hints/place";
import { colourRows } from "./colours";
import { isPicture, languageOf, oldName, wasRenamed, type FileDiff } from "./file";
import { useNear } from "./near";
import { Pictures, type Ends } from "./pictures";
import { pairRows, parsePatch, type Row } from "./rows";
import { SplitTable } from "./split";
import { statusLook } from "./status";
import type { TableProps } from "./talk";
import { ThreadView } from "./thread-view";
import { talkOf, type ReviewHooks, type Thread } from "./threads";
import { UnifiedTable } from "./unified";
import type { DiffView } from "./view";

export interface FileCardProps {
  file: FileDiff;
  id: string;
  view: DiffView;
  ends: Ends;
  review: ReviewHooks | undefined;
  /** The address names a comment in this file. */
  wanted: boolean;
  /** What a language server says of the file. */
  hints: readonly Hint[] | undefined;
}

/* One file of the diff: its name and what happened to it, and its rows, once
 * they are near the window. A file with an open thread is always drawn, so
 * the browser's own search finds what was said. */
export function FileCard({ file, id, view, ends, review, wanted, hints }: FileCardProps) {
  const place = React.useRef<HTMLElement>(null);
  const near = useNear(place);
  const [open, setOpen] = React.useState(true);
  const [composing, setComposing] = React.useState<string | null>(null);
  React.useEffect(() => {
    if (wanted) setOpen(true);
  }, [wanted]);
  const rows = React.useMemo(() => (file.patch === null ? [] : parsePatch(file.patch)), [file.patch]);
  const { lines, outdated } = React.useMemo(() => talkOf(file.filename, rows, review), [file.filename, rows, review]);
  const talked = [...outdated, ...[...lines.values()].flatMap((said) => said.threads)].some((thread) => !thread.root.resolved);
  const drawn = near || wanted || talked;
  return (
    <section
      ref={place}
      id={id}
      tabIndex={-1}
      aria-label={file.filename}
      className="scroll-mt-4 overflow-hidden rounded-card border border-line bg-surface outline-none"
      data-file-diff={file.filename}
    >
      <CardHeader file={file} open={open} setOpen={setOpen} />
      {open && !drawn && <Undrawn rows={rows} view={view} />}
      {open && drawn && (
        <>
          <FileWords file={file} />
          {file.binary && file.content_changed !== false && isPicture(file.filename) && <Pictures file={file} ends={ends} />}
          {rows.length > 0 && (
            <FileRows view={view} hints={hints} path={file.filename} rows={rows} review={review} said={lines} composing={composing} setComposing={setComposing} />
          )}
          {outdated.length > 0 && review !== undefined && <Outdated threads={outdated} review={review} />}
        </>
      )}
    </section>
  );
}

function CardHeader({ file, open, setOpen }: { file: FileDiff; open: boolean; setOpen: (open: boolean) => void }) {
  const t = useT();
  const { tone, label } = statusLook(file);
  return (
    <header className={cn("flex flex-wrap items-center gap-2 bg-sunk/60 px-3 py-2 text-[13px]", open && "border-b border-line")}>
      <Button variant="ghost" size="icon-xs" aria-expanded={open} aria-label={t(open ? "git.diff.fold" : "git.diff.unfold")} onClick={() => setOpen(!open)}>
        <KeylineIcon icon={open ? ArrowDown : ArrowRight} size={14} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </Button>
      <span className="min-w-0 font-mono text-[12.5px] font-medium wrap-anywhere text-ink">
        {wasRenamed(file) ? `${oldName(file)} → ` : ""}
        {file.filename}
      </span>
      <Badge variant={tone} className={tone === "neutral" ? "text-ink" : undefined}>
        {t(label)}
      </Badge>
      {file.additions + file.deletions > 0 && !file.binary && (
        <span className="ml-auto text-[12px] whitespace-nowrap" data-line-counts>
          <span className="text-ok">+{file.additions}</span> <span className="text-crit">−{file.deletions}</span>
        </span>
      )}
    </header>
  );
}

/** What a file's rows cannot say: a new name, a new mode, or why there are
 *  no rows. */
function wordsFor(file: FileDiff): MessageKey[] {
  const words: MessageKey[] = [];
  const same = file.content_changed === false;
  if (same && wasRenamed(file)) words.push("gitFiles.renamedOnly");
  if (file.mode_change === "executable") words.push("gitFiles.executable");
  if (file.mode_change === "not_executable") words.push("gitFiles.notExecutable");
  if (same || file.patch !== null) return words;
  if (file.too_large) words.push("git.diff.tooLarge");
  else if (!file.binary) words.push(file.status === "added" || file.status === "deleted" ? "gitFiles.empty" : "git.diff.nothing");
  else if (isPicture(file.filename)) return words;
  else if (file.status === "added") words.push("gitFiles.binaryAdded");
  else words.push(file.status === "deleted" ? "gitFiles.binaryDeleted" : "git.diff.binary");
  return words;
}

function FileWords({ file }: { file: FileDiff }) {
  const t = useT();
  const words = wordsFor(file);
  if (words.length === 0) return null;
  return (
    <p className="px-4 py-3 text-[13px] text-ink" data-file-words>
      {words.map((key) => t(key)).join(" ")}
    </p>
  );
}

/** As tall as the rows will be, so nothing jumps when they are drawn. */
function Undrawn({ rows, view }: { rows: readonly Row[]; view: DiffView }) {
  const count = view === "split" ? pairRows(rows).length : rows.length;
  return <div aria-hidden="true" className="min-h-12" style={{ height: count * 20 }} data-undrawn />;
}

/* The highlighter runs here, so only for a file that is drawn. */
function FileRows({ view, hints, ...table }: Omit<TableProps, "pieces"> & { view: DiffView; hints: readonly Hint[] | undefined }) {
  const { rows, path } = table;
  const coloured = React.useMemo(() => colourRows(rows, languageOf(path)), [rows, path]);
  const pieces = React.useMemo(() => (hints === undefined ? coloured : withHints(rows, coloured, hints)), [rows, coloured, hints]);
  return (
    <div className="overflow-x-auto">
      <table className={cn("w-full border-collapse font-mono text-[12.5px] leading-[20px]", view === "split" && "table-fixed", codeColours())} data-diff-view={view}>
        {view === "split" ? <SplitTable {...table} pieces={pieces} /> : <UnifiedTable {...table} pieces={pieces} />}
      </table>
    </div>
  );
}

/* Threads whose line the diff no longer shows still belong to the file. */
function Outdated({ threads, review }: { threads: readonly Thread[]; review: ReviewHooks }) {
  const t = useT();
  return (
    <div className="flex flex-col gap-3 border-t border-line bg-ground px-3 py-3">
      <p className="text-[12.5px] text-ink">{t("git.review.outdated")}</p>
      {threads.map((thread) => (
        <ThreadView key={thread.root.id} thread={thread} review={review} />
      ))}
    </div>
  );
}
