/* The strip under the ribbon for finding and replacing words on the page.
 * Ctrl F opens it; the buttons work on the same matches the page paints. */

import * as React from "react";
import { HugeiconsIcon } from "@hugeicons/react";
import { ArrowDown01Icon, ArrowUp01Icon, Cancel01Icon, Search01Icon } from "@hugeicons/core-free-icons";
import type { EditorState } from "prosemirror-state";
import type { EditorView } from "prosemirror-view";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Tooltip, TooltipContent, TooltipTrigger } from "@/components/ui/tooltip";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { findKey, findStep, replaceAllHits, replaceHit, runFind, setFind } from "./find";

export function FindBar({ view, state, onClose }: { view: EditorView | null; state: EditorState | null; onClose: () => void }) {
  const t = useT();
  const found = state === null ? undefined : findKey.getState(state);
  const [value, setValue] = React.useState(found?.query ?? "");
  const [replacement, setReplacement] = React.useState("");
  const input = React.useRef<HTMLInputElement>(null);

  React.useEffect(() => {
    input.current?.focus();
  }, []);

  // Keep the box in step with a query changed elsewhere (a shortcut, for
  // example), but do not fight someone typing in it.
  React.useEffect(() => {
    if (found !== undefined && found.query !== value) setValue(found.query);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [found?.query]);

  const search = (next: string) => {
    setValue(next);
    runFind(view, setFind({ query: next, current: 0 }));
  };
  const step = (by: number) => runFind(view, findStep(by));

  return (
    <div
      className="paper-chrome-bar flex flex-wrap items-center gap-2 border-b border-hair bg-sunk px-2 py-1.5 text-[13px] sm:px-3"
      role="search"
      aria-label={t("paper.find.title")}
      data-testid="paper-find"
    >
      <HugeiconsIcon icon={Search01Icon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      <Input
        ref={input}
        type="text"
        className="h-8 w-48"
        value={value}
        placeholder={t("paper.find.title")}
        aria-label={t("paper.find.title")}
        data-testid="paper-find-input"
        onChange={(e) => search(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            step(e.shiftKey ? -1 : 1);
          } else if (e.key === "Escape") {
            e.preventDefault();
            onClose();
          }
        }}
      />
      <span className="min-w-20 tabular-nums text-muted" data-testid="paper-find-count">
        {found !== undefined && found.hits.length > 0 ? t("paper.find.count", { n: found.current + 1, of: found.hits.length }) : t("paper.find.none")}
      </span>
      <Tooltip>
        <TooltipTrigger
          render={
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={t("paper.find.case")}
              aria-pressed={found?.caseSensitive === true}
              data-testid="paper-find-case"
              className={cn("size-7", found?.caseSensitive === true && "bg-accent-wash text-accent")}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => runFind(view, setFind({ caseSensitive: !(found?.caseSensitive === true), current: 0 }))}
            />
          }
        >
          <span className="text-[13px] font-semibold">Aa</span>
        </TooltipTrigger>
        <TooltipContent side="bottom">{t("paper.find.case")}</TooltipContent>
      </Tooltip>
      <Button variant="ghost" size="icon-sm" aria-label={t("paper.find.previous")} data-testid="paper-find-prev" onMouseDown={(e) => e.preventDefault()} onClick={() => step(-1)}>
        <HugeiconsIcon icon={ArrowUp01Icon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </Button>
      <Button variant="ghost" size="icon-sm" aria-label={t("paper.find.next")} data-testid="paper-find-next" onMouseDown={(e) => e.preventDefault()} onClick={() => step(1)}>
        <HugeiconsIcon icon={ArrowDown01Icon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </Button>
      <span aria-hidden="true" className="mx-1 h-5 w-px shrink-0 bg-line" />
      <Input
        type="text"
        className="h-8 w-40"
        value={replacement}
        placeholder={t("paper.find.replaceWith")}
        aria-label={t("paper.find.replaceWith")}
        data-testid="paper-find-replace-input"
        onChange={(e) => setReplacement(e.target.value)}
      />
      <Button variant="ghost" size="sm" data-testid="paper-find-replace" onMouseDown={(e) => e.preventDefault()} onClick={() => runFind(view, replaceHit(replacement))}>
        {t("paper.find.replace")}
      </Button>
      <Button variant="ghost" size="sm" data-testid="paper-find-replace-all" onMouseDown={(e) => e.preventDefault()} onClick={() => runFind(view, replaceAllHits(replacement))}>
        {t("paper.find.replaceAll")}
      </Button>
      <Button variant="ghost" size="icon-sm" className="ml-auto" aria-label={t("paper.find.close")} data-testid="paper-find-close" onClick={onClose}>
        <HugeiconsIcon icon={Cancel01Icon} size={16} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
      </Button>
    </div>
  );
}
