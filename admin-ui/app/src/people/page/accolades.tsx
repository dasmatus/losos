import * as React from "react";
import { Button } from "@/components/ui/button";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import { ArrowDown, ArrowUp, Delete, Pen, Plus, Trophy } from "@keyline-icons/react";
import { AccoladeDialog } from "./accolade-dialog";
import { most, moved, type Accolade } from "./api";
import { Medal } from "./medal";
import { MoveButton, ShowcaseCard, type Arranging } from "./showcase";

function AccoladeTile({ accolade, children }: { accolade: Accolade; children?: React.ReactNode }) {
  return (
    <li data-testid="accolade" className="flex min-w-0 flex-col rounded-control border border-hair p-3">
      <div className="flex min-w-0 items-start gap-3">
        <Medal emblem={accolade.emblem} />
        <div className="min-w-0 flex-1 self-center">
          <h3 className="text-[14px] leading-snug font-medium break-words text-ink">{accolade.title}</h3>
          {accolade.note !== "" && <p className="mt-0.5 text-[13px] leading-snug break-words text-ink/80">{accolade.note}</p>}
        </div>
      </div>
      {children}
    </li>
  );
}

/** What someone is proud of, in their own words and their own order. */
export function Accolades({
  accolades,
  arranging,
  save,
}: {
  accolades: readonly Accolade[];
  arranging: Arranging | undefined;
  save: (next: Accolade[]) => Promise<boolean>;
}) {
  const t = useT();
  const [editing, setEditing] = React.useState<number | "new" | null>(null);
  const busy = arranging?.busy ?? false;
  const put = (written: Accolade) =>
    save(editing === "new" ? [...accolades, written] : accolades.map((old, at) => (at === editing ? written : old)));
  return (
    <ShowcaseCard
      id="accolades"
      icon={Trophy}
      title={t("profile.page.accolades")}
      arranging={arranging}
      action={
        arranging !== undefined && (
          <Button
            size="sm"
            variant="secondary"
            disabled={busy || accolades.length >= most.accolades}
            onClick={() => setEditing("new")}
            data-testid="accolade-add"
          >
            <KeylineIcon icon={Plus} size={15} aria-hidden="true" />
            {t("profile.page.accolade.add")}
          </Button>
        )
      }
    >
      {accolades.length === 0 ? (
        <p className="px-4 py-5 text-[13px] text-ink">{t("profile.page.accolade.none")}</p>
      ) : (
        <ul className="grid gap-2 p-3 sm:grid-cols-2">
          {accolades.map((accolade, at) => (
            <AccoladeTile key={`${at}-${accolade.title}`} accolade={accolade}>
              {arranging !== undefined && (
                <div className="mt-1 -mb-1 flex justify-end">
                  <MoveButton icon={ArrowUp} label={t("profile.page.up", { part: accolade.title })} busy={busy} onPress={at === 0 ? undefined : () => void save(moved(accolades, at, -1))} />
                  <MoveButton icon={ArrowDown} label={t("profile.page.down", { part: accolade.title })} busy={busy} onPress={at === accolades.length - 1 ? undefined : () => void save(moved(accolades, at, 1))} />
                  <MoveButton icon={Pen} label={t("profile.page.edit", { part: accolade.title })} busy={busy} onPress={() => setEditing(at)} />
                  <MoveButton icon={Delete} label={t("profile.page.delete", { part: accolade.title })} busy={busy} onPress={() => void save(accolades.filter((_, other) => other !== at))} />
                </div>
              )}
            </AccoladeTile>
          ))}
        </ul>
      )}
      {editing !== null && (
        <AccoladeDialog
          accolade={editing === "new" ? null : (accolades[editing] ?? null)}
          onClose={() => setEditing(null)}
          onSave={put}
        />
      )}
    </ShowcaseCard>
  );
}
