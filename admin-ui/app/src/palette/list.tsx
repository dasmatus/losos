import * as React from "react";
import { Spinner } from "@/components/ui/spinner";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { Search } from "@keyline-icons/react";
import { PaletteFoot } from "./foot";
import { PaletteGroup, optionId } from "./group";
import { useListKeys } from "./list-keys";
import { rowForEnter } from "./order";
import type { PaletteRow, RowGroup } from "./row";

/* The search box and the groups of rows under it, by the ARIA combobox
 * pattern: the input keeps focus, the arrow keys move a highlighted option
 * (aria-activedescendant), Enter opens it. cmdk and Radix were not used
 * because the admin page's `style-src 'self'` refuses the <style> element
 * their scroll lock injects. */
export function PaletteList<Row extends PaletteRow>({
  text,
  query,
  onText,
  label,
  placeholder,
  groups,
  onChoose,
  menu,
  hint,
}: {
  text: string;
  /** What of the text is looked for, as the line for no answer quotes it. */
  query: string;
  onText: (text: string) => void;
  label: string;
  placeholder: string;
  groups: readonly RowGroup<Row>[];
  onChoose: (row: Row, newTab: boolean) => void;
  /** A row's right-click menu, as a ref (lib/context-menu.ts). */
  menu?: (row: Row) => React.Ref<HTMLDivElement>;
  /** One more key for the line at the foot. */
  hint?: React.ReactNode;
}) {
  const t = useT();
  const [activeId, setActiveId] = React.useState<string | null>(null);
  const listId = React.useId();
  const options = groups.flatMap((group) => group.items);
  const active = rowForEnter(options, activeId);
  const stillLooking = groups.some((group) => group.note?.busy === true);

  React.useEffect(() => {
    if (active === null) return;
    document.getElementById(optionId(listId, active))?.scrollIntoView({ block: "nearest" });
  }, [active, listId]);

  const onKeyDown = useListKeys({ options, active, setActiveId, onChoose });

  return (
    <>
      <div className="flex items-center gap-2.5 border-b border-hair px-4">
        <KeylineIcon
          icon={Search}
          size={17}
          strokeWidth={1.5}
          color="currentColor"
          className="shrink-0 text-faint"
          aria-hidden="true"
        />
        <input
          type="text"
          role="combobox"
          aria-label={label}
          aria-expanded="true"
          aria-controls={listId}
          aria-autocomplete="list"
          aria-activedescendant={active === null ? undefined : optionId(listId, active)}
          autoFocus
          autoComplete="off"
          spellCheck={false}
          value={text}
          placeholder={placeholder}
          onChange={(event) => {
            onText(event.target.value);
            setActiveId(null);
          }}
          onKeyDown={onKeyDown}
          className="h-12 min-w-0 flex-1 bg-transparent text-[15px] text-ink outline-none placeholder:text-faint"
        />
        {stillLooking && <Spinner size={15} label={t("palette.looking")} className="text-faint" />}
      </div>

      <div id={listId} role="listbox" aria-label={t("palette.results")} className="min-h-0 flex-1 overflow-y-auto p-1.5">
        {groups.length === 0 && (
          <p className="animate-fade-in px-3 py-6 text-center text-[13px] text-muted">
            {t("palette.noMatch", { query: query.trim() })}
          </p>
        )}
        {groups.map((group) => (
          <PaletteGroup
            key={group.id}
            listId={listId}
            group={group}
            active={active}
            menu={menu}
            onHover={setActiveId}
            onChoose={onChoose}
          />
        ))}
      </div>

      <PaletteFoot hint={hint} />
    </>
  );
}
