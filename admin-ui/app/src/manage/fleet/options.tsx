import * as React from "react";
import { Alert, AlertDescription } from "@/components/ui/alert";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { useT } from "@/lib/i18n-react";
import { ApplyBar } from "@/screens/settings/apply-bar";
import { DangerDialog } from "@/screens/settings/danger-dialog";
import { PaneFolds } from "@/screens/settings/folds";
import { fold, matches } from "@/screens/settings/option-search";
import { paneById } from "@/screens/settings/panes";
import { Group, PaneSection } from "@/screens/settings/rows";
import { FleetOptionRow } from "./row";
import { inOrder, paneOf, paneOrder, titleOf } from "./titles";
import type { FleetForm, FleetRow } from "./use-fleet";

/** The options in folds named after the panes of a box, with one Apply. */
export function FleetOptions({ form, only, note }: { form: FleetForm<unknown>; only: boolean; note: string }) {
  const t = useT();
  const searchId = React.useId();
  const [search, setSearch] = React.useState("");
  const [asking, setAsking] = React.useState(false);
  const query = fold(search.trim());
  const found = (row: FleetRow): boolean => {
    const title = titleOf(row.name);
    return !row.hidden && !row.readOnly && (matches(row, query) || (title !== null && fold(t(title)).includes(query)));
  };
  const shown = form.rows.filter(found).sort(inOrder);
  const dangerous = form.rows.filter((row) => row.danger && row.name in form.draft).map((row) => row.name);

  if (form.failed !== null && form.answer === null) {
    return (
      <Alert variant="crit">
        <AlertDescription>{t("fleet.failed", { message: form.failed })}</AlertDescription>
      </Alert>
    );
  }
  if (form.answer === null) return null;
  if (form.rows.length === 0) {
    return <p className="px-1.5 py-6 text-[13.5px] text-ink">{t(only ? "fleet.boxEmpty" : "fleet.empty")}</p>;
  }
  return (
    <>
      <div className="mb-4">
        <Label htmlFor={searchId} className="sr-only">
          {t("advanced.search.label")}
        </Label>
        <Input
          id={searchId}
          type="search"
          value={search}
          placeholder={t("advanced.search.placeholder")}
          autoComplete="off"
          spellCheck={false}
          className="max-w-xs"
          onChange={(event) => setSearch(event.target.value)}
        />
      </div>
      {shown.length === 0 && (
        <p className="px-1.5 py-6 text-[13.5px] text-ink" role="status">
          {t("advanced.search.noMatch", { query: search.trim() })}
        </p>
      )}
      <PaneFolds>
        {paneOrder.map((pane) => {
          const rows = shown.filter((row) => paneOf(row) === pane);
          if (rows.length === 0) return null;
          return (
            <PaneSection key={pane} title={t(paneById(pane).labelKey)}>
              <Group>
                {rows.map((row) => (
                  <FleetOptionRow key={row.name} row={row} form={form} only={only} />
                ))}
              </Group>
            </PaneSection>
          );
        })}
      </PaneFolds>
      <ApplyBar form={{ ...form, apply: () => (dangerous.length > 0 ? setAsking(true) : form.apply()) }} note={note} />
      <DangerDialog
        names={asking ? dangerous.join(", ") : null}
        onKeep={() => setAsking(false)}
        onChange={() => {
          setAsking(false);
          form.apply();
        }}
      />
    </>
  );
}
