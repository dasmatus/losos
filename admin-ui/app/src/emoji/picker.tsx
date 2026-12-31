/* The emoji picker every app shares: a search field, a row of categories,
 * the grid, and a footer with the emoji under the pointer and the skin
 * tone. Recent picks and the tone are remembered for the whole box's
 * pages (memory.ts). Typing searches names and words in the page's
 * language and in English; Enter takes the first hit, Down goes into the
 * grid. The caller decides what a pick does: put it in text, or react. */

import * as React from "react";
import { Clock } from "@keyline-icons/react";
import { Spinner } from "@/components/ui/spinner";
import { SearchInput } from "@/components/ui/search-input";
import { KeylineIcon } from "@/lib/icon";
import { useLocale, useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { Group, search, toned, useEmoji, type Emoji } from "./data";
import { EmojiGrid, type Cell, type GridHandle, type Section } from "./grid";
import { remember, useRecent, useTone } from "./memory";
import { ToneRow } from "./tone-row";

/** The emoji that stands for a group on its tab. */
function groupIcon(group: Group): string {
  return ["😀", "👋", "🐻", "🍔", "✈️", "⚽", "💡", "🔣", "🏁"][group] ?? "😀";
}

function useSections(list: Emoji[] | null, query: string, tone: number): Section[] {
  const t = useT();
  const recent = useRecent();
  return React.useMemo(() => {
    if (list === null) return [];
    const cell = (item: Emoji): Cell => ({ emoji: toned(item, tone), name: item.name });
    if (query.trim() !== "") return [{ id: "results", label: t("emoji.found", { count: search(list, query).length }), cells: search(list, query).map(cell) }];
    const names = new Map(list.flatMap((item) => [item.emoji, ...(item.tones ?? [])].map((e) => [e, item.name] as const)));
    const recentCells = recent.filter((e) => names.has(e)).map((e) => ({ emoji: e, name: names.get(e) ?? e }));
    const groups = Object.values(Group).filter((g): g is Group => typeof g === "number");
    const sections = groups.map((group) => ({ id: String(group), label: t(`emoji.group.${group}`), cells: list.filter((item) => item.group === group).map(cell) }));
    return recentCells.length > 0 ? [{ id: "recent", label: t("emoji.group.recent"), cells: recentCells }, ...sections] : sections;
  }, [list, query, tone, recent, t]);
}

export function EmojiPicker({ onPick, className }: { onPick: (emoji: string) => void; className?: string }) {
  const t = useT();
  const list = useEmoji(useLocale());
  const [tone, setTone] = useTone();
  const [query, setQuery] = React.useState("");
  const [shown, setShown] = React.useState<Cell | null>(null);
  const [current, setCurrent] = React.useState("recent");
  const sections = useSections(list, query, tone);
  const grid = React.useRef<GridHandle>(null);
  const field = React.useRef<HTMLInputElement>(null);
  const body = React.useRef<HTMLDivElement>(null);
  const pick = (emoji: string): void => {
    remember(emoji);
    onPick(emoji);
  };
  // Enter pressed before the list came: the first hit goes in once it does.
  const [early, setEarly] = React.useState(false);
  React.useEffect(() => {
    if (!early || list === null) return;
    setEarly(false);
    const first = sections[0]?.cells[0];
    if (first !== undefined) pick(first.emoji);
  });
  const sectionNodes = (): HTMLElement[] => [...(body.current?.querySelectorAll<HTMLElement>("[data-section]") ?? [])];
  const jump = (id: string): void => {
    const node = sectionNodes().find((n) => n.dataset["section"] === id);
    const scroller = body.current?.querySelector<HTMLElement>("[data-slot=emoji-grid]");
    if (node !== undefined && scroller !== null && scroller !== undefined) scroller.scrollTop = node.offsetTop - scroller.offsetTop;
    setCurrent(id);
  };
  const spy = (top: number): void => {
    const scroller = body.current?.querySelector<HTMLElement>("[data-slot=emoji-grid]");
    const passed = sectionNodes().filter((n) => n.offsetTop - (scroller?.offsetTop ?? 0) <= top + 8);
    setCurrent(passed.at(-1)?.dataset["section"] ?? sections[0]?.id ?? "recent");
  };
  // The tabs stay while searching, so the popup keeps its size; a tab
  // then ends the search and goes to its group.
  const [tabs, setTabs] = React.useState<string[]>([]);
  React.useEffect(() => {
    if (query.trim() === "" && sections.length > 0) setTabs(sections.map((s) => s.id));
  }, [query, sections]);
  const [pending, setPending] = React.useState<string | null>(null);
  React.useLayoutEffect(() => {
    if (pending === null || query.trim() !== "") return;
    jump(pending);
    setPending(null);
  });
  const showTab = (id: string): void => {
    setQuery("");
    setPending(id);
  };
  const preview = shown ?? sections[0]?.cells[0] ?? null;
  return (
    <div ref={body} data-slot="emoji-picker" className={cn("flex w-[19.5rem] flex-col", className)}>
      <div className="p-2">
        <SearchInput
          ref={field}
          autoFocus
          value={query}
          aria-label={t("emoji.search")}
          placeholder={t("emoji.search")}
          onChange={(event) => {
            setQuery(event.currentTarget.value);
            setEarly(false);
          }}
          onKeyDown={(event) => {
            const first = sections[0]?.cells[0];
            if (event.key === "Enter" && query.trim() !== "" && first !== undefined) {
              event.preventDefault();
              pick(first.emoji);
            } else if (event.key === "Enter" && query.trim() !== "" && list === null) {
              event.preventDefault();
              setEarly(true);
            } else if (event.key === "ArrowDown") {
              event.preventDefault();
              grid.current?.focusFirst();
            }
          }}
        />
      </div>
      {tabs.length > 0 && (
        <div role="toolbar" aria-label={t("emoji.categories")} className="flex justify-between border-b border-line px-2 pb-1">
          {tabs.map((id) => (
            <button
              key={id}
              type="button"
              aria-label={id === "recent" ? t("emoji.group.recent") : t(`emoji.group.${Number(id) as Group}`)}
              title={id === "recent" ? t("emoji.group.recent") : t(`emoji.group.${Number(id) as Group}`)}
              aria-pressed={query.trim() === "" && current === id}
              onClick={() => showTab(id)}
              className={cn("grid size-7 place-items-center rounded-control text-[16px] leading-none hover:bg-sunk", query.trim() === "" && current === id && "bg-accent-wash")}
            >
              {id === "recent" ? <KeylineIcon icon={Clock} className="size-4" /> : groupIcon(Number(id) as Group)}
            </button>
          ))}
        </div>
      )}
      {list === null ? (
        <div className="grid h-64 place-items-center">
          <Spinner size={22} label={t("emoji.loading")} />
        </div>
      ) : sections[0]?.cells.length === 0 ? (
        <p className="grid h-64 place-items-center px-4 text-center text-[13px] text-ink">{t("emoji.none", { query: query.trim() })}</p>
      ) : (
        <EmojiGrid ref={grid} sections={sections} label={t("emoji.picker")} onPick={pick} onShow={setShown} onLeave={() => field.current?.focus()} onScroll={spy} />
      )}
      <div className="flex h-11 items-center gap-2 border-t border-line px-2">
        <span aria-hidden className="w-7 text-center text-[22px] leading-none">{preview?.emoji ?? ""}</span>
        <span className="min-w-0 flex-1 truncate text-[12.5px] text-ink">{preview?.name ?? ""}</span>
        <ToneRow tone={tone} onTone={setTone} />
      </div>
      <span className="sr-only" aria-live="polite">{query.trim() === "" ? "" : (sections[0]?.label ?? "")}</span>
    </div>
  );
}
