import * as React from "react";
import { fleet, fleetBox, fleetBoxSet, fleetSet } from "@/graph/manage/fleet";
import type { Fleet, FleetBoxSettings } from "@/graph/manage/fleet-types";
import { useT } from "@/lib/i18n-react";
import { PaneHeader } from "@/screens/settings/rows";
import { FleetOptions } from "./options";
import { fleetRead, useFleet, type FleetSource } from "./use-fleet";

/** The shared values, and how far each box is with them. */
export const everyBoxRead = fleetRead<Fleet>("fleet", () => fleet());

/** The values set for the box called `id`. */
export const oneBoxRead = (id: string) => fleetRead<FleetBoxSettings>(`fleet of ${id}`, () => fleetBox({ id }));

const everyBox: FleetSource<Fleet> = {
  read: everyBoxRead,
  save: (input) => fleetSet({ input }),
};

/** Settings: one value for every box joined to this gateway. */
export function FleetSettings() {
  const t = useT();
  const form = useFleet(everyBox);
  const count = form.answer?.boxes.length ?? 0;
  return (
    <>
      <PaneHeader title={count > 0 ? t("fleet.titleCount", { count }) : t("fleet.title")} summary={t("fleet.summary")} />
      <FleetOptions form={form} only={false} note={t("fleet.note")} />
    </>
  );
}

/** The values set for one box alone, over the shared ones. */
export function BoxSettings({ id }: { id: string }) {
  const t = useT();
  const source = React.useMemo<FleetSource<FleetBoxSettings>>(
    () => ({
      read: oneBoxRead(id),
      save: (input) => fleetBoxSet({ id, input }),
    }),
    [id],
  );
  const form = useFleet(source);
  return (
    <div className="mt-8">
      <FleetOptions form={form} only note={t("fleet.boxNote", { name: id })} />
    </div>
  );
}
