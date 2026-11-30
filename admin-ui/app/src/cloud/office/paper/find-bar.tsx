/* The find bar, as Firefox draws it: a small floating strip at the top of
 * the page. Typing looks as you type and lands on the first match; Enter and
 * Shift Enter walk the matches, wrapping round; Escape closes it and gives
 * the page its focus back. Replace stays one click away in a second row. */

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
import { dispatchFind, findKey, findStep, replaceAllHits, replaceHit, setFindQuery } from "./find";

export function FindBar({
  view,
  state,
  focusTick,
  replace,
  onReplaceToggle,
  onClose,
}: {
  view: EditorView | null;
  state: EditorState | null;
  focusTick: number;
  replace: boolean;
  onReplaceToggle: (open: boolean) => void;
  onClose: () => void;
}) {
  const t = useT();
  const found = state === null ? undefined : findKey.getState(state);
  const [value, setValue] = React.useState(found?.query ?? "");
  const [replacement, setReplacement] = React.useState("");
  const input = React.useRef<HTMLInputElement>(null);

  // Ctrl F with the bar already up selects the previous query, as it does
  // in Firefox. A first open focuses the box too.
  React.useEffect(() => {
    input.current?.focus();
    input.current?.select();
  }, [focusTick]);

  const close = () => {
    onClose();
    view?.focus();
  };
  const search = (next: string, caseSensitive = found?.caseSensitive === true) => {
    setValue(next);
    dispatchFind(view, setFindQuery(next, caseSensitive));
  };
  const step = (by: number) => dispatchFind(view, findStep(by));

  return (
    <div className="paper-find-bar" role="search" aria-label={t("paper.find.title")} data-testid="paper-find">
      <div className="paper-find-row">
        <div className="paper-find-field">
          <HugeiconsIcon icon={Search01Icon} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" className="paper-find-icon" />
          <Input
            ref={input}
            type="text"
            className="paper-find-input"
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
                close();
              }
            }}
          />
          <span className="paper-find-count" data-testid="paper-find-count">
            {found !== undefined && found.hits.length > 0 ? t("paper.find.count", { n: found.current + 1, of: found.hits.length }) : t("paper.find.none")}
          </span>
        </div>
        <Button variant="ghost" size="icon-sm" className="paper-find-button" aria-label={t("paper.find.previous")} data-testid="paper-find-prev" onMouseDown={(e) => e.preventDefault()} onClick={() => step(-1)}>
          <HugeiconsIcon icon={ArrowUp01Icon} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
        <Button variant="ghost" size="icon-sm" className="paper-find-button" aria-label={t("paper.find.next")} data-testid="paper-find-next" onMouseDown={(e) => e.preventDefault()} onClick={() => step(1)}>
          <HugeiconsIcon icon={ArrowDown01Icon} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
        <Tooltip>
          <TooltipTrigger
            render={
              <Button
                variant="ghost"
                size="icon-sm"
                className={cn("paper-find-button", found?.caseSensitive === true && "paper-find-on")}
                aria-label={t("paper.find.case")}
                aria-pressed={found?.caseSensitive === true}
                data-testid="paper-find-case"
                onMouseDown={(e) => e.preventDefault()}
                onClick={() => search(value, !(found?.caseSensitive === true))}
              />
            }
          >
            <span className="text-[12px] font-semibold">Aa</span>
          </TooltipTrigger>
          <TooltipContent side="bottom">{t("paper.find.case")}</TooltipContent>
        </Tooltip>
        <Button
          variant="ghost"
          size="sm"
          className={cn("paper-find-button", replace && "paper-find-on")}
          aria-pressed={replace}
          data-testid="paper-find-replace-toggle"
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => onReplaceToggle(!replace)}
        >
          {t("paper.find.replace")}
        </Button>
        <Button variant="ghost" size="icon-sm" className="paper-find-button" aria-label={t("paper.find.close")} data-testid="paper-find-close" onClick={close}>
          <HugeiconsIcon icon={Cancel01Icon} size={15} strokeWidth={1.5} color="currentColor" aria-hidden="true" />
        </Button>
      </div>
      {replace && (
        <div className="paper-find-row paper-find-replace-row">
          <Input
            type="text"
            className="paper-find-input"
            value={replacement}
            placeholder={t("paper.find.replaceWith")}
            aria-label={t("paper.find.replaceWith")}
            data-testid="paper-find-replace-input"
            onChange={(e) => setReplacement(e.target.value)}
          />
          <Button variant="ghost" size="sm" className="paper-find-button" data-testid="paper-find-replace" onMouseDown={(e) => e.preventDefault()} onClick={() => dispatchFind(view, replaceHit(replacement))}>
            {t("paper.find.replace")}
          </Button>
          <Button variant="ghost" size="sm" className="paper-find-button" data-testid="paper-find-replace-all" onMouseDown={(e) => e.preventDefault()} onClick={() => dispatchFind(view, replaceAllHits(replacement))}>
            {t("paper.find.replaceAll")}
          </Button>
        </div>
      )}
    </div>
  );
}
