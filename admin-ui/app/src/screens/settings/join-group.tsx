import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { isStockName } from "./mesh-names";
import { NeedsNameRow } from "./needs-name-row";
import { Group, GroupCaption, PaneSection, SwitchRow } from "./rows";
import type { SettingsForm } from "./use-settings-form";

/** Joining the mesh on a box that decides it itself. A box a gateway manages
 *  has the steps instead (mesh-steps.tsx). */
export function JoinGroup({ form }: { form: SettingsForm }) {
  const t = useT();
  const joinId = React.useId();
  const draft = form.draft;
  const joined = draft?.clusterEnable ?? false;
  /* modules/cluster.nix asserts a name of the box's own before it may join,
   * read off the draft so renaming the box in Network frees the switch for
   * the same apply. lososd refuses the same apply (`MeshName::check`). Only
   * turning on is held back: a box already joined can leave. The Swarm join
   * itself needs no edge, whether the tunnel is on or not. */
  const needs =
    !joined && !(form.saved?.clusterEnable ?? false) && isStockName(draft?.hostName ?? "")
      ? t("panes.mesh.needsName")
      : null;
  return (
    <PaneSection title={t("panes.mesh.otherBoxes")}>
      <Group>
        {needs !== null && form.ready && <NeedsNameRow why={needs} />}
        <SwitchRow
          id={joinId}
          option="cluster.enable"
          title={t("panes.mesh.join")}
          why={form.locked ? undefined : needs}
          checked={joined}
          disabled={form.locked || !form.ready || form.fixed || needs !== null}
          onCheckedChange={(next) => form.set("clusterEnable", next)}
          last
        />
      </Group>
      <GroupCaption>{t("panes.mesh.joinCaption")}</GroupCaption>
    </PaneSection>
  );
}
