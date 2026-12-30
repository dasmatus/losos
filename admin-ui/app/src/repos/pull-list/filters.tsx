import type * as React from "react";
import { PersonAvatar } from "@/components/person";
import { Badge, BadgeRemove } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { cn } from "@/lib/utils";
import { ArrowDown, Check } from "@keyline-icons/react";
import { useFaces, useMe } from "../store";
import type { ListedPull } from "./api";
import { cleared, facets, narrowed, sorts, toggled, valuesOf, withValue, type Asked, type Facet } from "./asked";
import { outcomes, reviewName } from "./marks";

/* The menus that narrow and sort the list, and the chips of what is
 * picked. A menu offers what the listed pull requests have. */

type Change = (change: (params: URLSearchParams) => URLSearchParams) => void;

function Menu({ label, name, on = false, children }: { label: string; name: string; on?: boolean; children: React.ReactNode }) {
  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <Button variant="ghost" size="sm" className={cn("gap-1 px-2 text-ink", on && "text-accent")} data-facet={name}>
            {label}
            <KeylineIcon icon={ArrowDown} size={12} strokeWidth={1.8} color="currentColor" aria-hidden="true" />
          </Button>
        }
      />
      <DropdownMenuContent className="max-h-80 overflow-y-auto" data-menu={name}>
        {children}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

function Choice({ on, stay = false, onPick, children }: { on: boolean; stay?: boolean; onPick: () => void; children: React.ReactNode }) {
  return (
    <DropdownMenuItem closeOnClick={!stay} onClick={onPick} aria-current={on ? "true" : undefined}>
      {children}
      <KeylineIcon icon={Check} size={14} strokeWidth={1.8} className={cn("ml-auto shrink-0 text-accent", !on && "invisible")} aria-hidden="true" />
    </DropdownMenuItem>
  );
}

/** A facet's value in the reader's words. */
function useWords(): (facet: Facet, value: string) => string {
  const t = useT();
  const faces = useFaces();
  const me = useMe();
  return (facet, value) => {
    if (facet === "label") return value;
    if (facet === "review") return t(reviewName(value) ?? "gitPulls.review.none");
    if (facet === "checks") return t(`gitPulls.checks.${outcomes().find((o) => o === value) ?? "none"}`);
    if (facet === "assignee" && value === "none") return t("tracker.unassigned");
    return value === me?.login ? t("tracker.me") : faces(value).displayName || value;
  };
}

/** What a menu lists: what the rows have and what is picked already. */
function offered(facet: Facet, pulls: readonly ListedPull[], picked: string[], words: (value: string) => string): string[] {
  if (facet === "review") return ["approved", "changes_requested", "requested", "none"];
  if (facet === "checks") return [...outcomes(), "none"];
  const all = new Set([...pulls.flatMap((p) => valuesOf(p, facet)), ...picked]);
  return [...all].sort((a, b) => words(a).localeCompare(words(b)));
}

export function PullFilters({ pulls, asked, onChange }: { pulls: readonly ListedPull[]; asked: Asked; onChange: Change }) {
  const t = useT();
  const words = useWords();
  const faces = useFaces();
  return (
    <div className="flex flex-wrap items-center gap-x-0.5" data-pull-filters>
      {facets().map((facet) => {
        const picked = asked.picked[facet];
        const values = offered(facet, pulls, picked, (v) => words(facet, v));
        if (values.length === 0) return null;
        return (
          <Menu key={facet} name={facet} label={t(`gitPulls.${facet}`)} on={picked.length > 0}>
            {values.map((v) => (
              <Choice key={v} stay on={picked.includes(v)} onPick={() => onChange((p) => toggled(p, facet, v))}>
                {(facet === "author" || (facet === "assignee" && v !== "none")) && <PersonAvatar person={faces(v)} size="xs" />}
                <span className="truncate">{words(facet, v)}</span>
              </Choice>
            ))}
          </Menu>
        );
      })}
      <Menu name="sort" label={t("gitPulls.sort", { by: t(`gitPulls.sort.${asked.sort}`) })}>
        {sorts().map((s) => (
          <Choice key={s} on={asked.sort === s} onPick={() => onChange((p) => withValue(p, "sort", s === "newest" ? "" : s))}>
            {t(`gitPulls.sort.${s}`)}
          </Choice>
        ))}
      </Menu>
    </div>
  );
}

/** What is picked, each with a cross, as the issue tracker shows it. */
export function PickedChips({ asked, onChange }: { asked: Asked; onChange: Change }) {
  const t = useT();
  const words = useWords();
  if (!narrowed(asked)) return null;
  const chips = facets().flatMap((facet) =>
    asked.picked[facet].map((v) => ({ key: `${facet} ${v}`, label: `${t(`gitPulls.${facet}`)}: ${words(facet, v)}`, clear: (p: URLSearchParams) => toggled(p, facet, v) })),
  );
  if (asked.q.trim() !== "") chips.unshift({ key: "q", label: `“${asked.q.trim()}”`, clear: (p) => withValue(p, "q", "") });
  return (
    <div className="flex flex-wrap items-center gap-1.5" data-filter-chips>
      {chips.map((c) => (
        <Badge key={c.key} variant="local">
          {c.label}
          <BadgeRemove onClick={() => onChange(c.clear)} aria-label={t("tracker.filter.remove", { what: c.label })} />
        </Badge>
      ))}
      <Button variant="link" size="xs" onClick={() => onChange(cleared)}>
        {t("tracker.filter.clear")}
      </Button>
    </div>
  );
}
