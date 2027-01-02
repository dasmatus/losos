import * as React from "react";

import { HelpLink } from "@/components/ui/help-link";
import { useT } from "@/lib/i18n-react";
import { heldWhy } from "./held-link";
import { LocalShareOff } from "./local-share-off";
import { isStockName } from "./mesh-names";
import { NeedsNameRow } from "./needs-name-row";
import { Group, GroupCaption, PaneSection, Row, RowText, RowValue, SwitchRow } from "./rows";
import type { EdgeView } from "./use-edge";
import type { SettingsForm } from "./use-settings-form";

/* Sharing with the network this box sits on, and nothing further
 * (losos.sharingLocally). The one switch runs hivemind and the Docker Swarm
 * too (modules/docker/swarm-side.nix), with an edge gateway in reach or
 * without. Only a stock name holds it back, since the boxes tell each other
 * apart by name; the name is read off the draft, so renaming the box in
 * Network frees the switch for the same apply. Turning off what is saved as
 * on asks first (local-share-off.tsx). The last row says which account the
 * shared side's apps run as, from the saved settings
 * (lososInternal.sideUser). */

export function LocalShareGroup({ view, form }: { view: EdgeView; form: SettingsForm }) {
  const t = useT();
  const id = React.useId();
  const [asking, setAsking] = React.useState(false);
  const saved = form.saved;
  const on = form.draft?.sharingLocally ?? false;
  const wasOn = saved?.sharingLocally ?? false;
  const unnamed = !wasOn && !on && isStockName(form.draft?.hostName ?? "");
  const gateways = (view.edge?.edges ?? [])
    .filter((edge) => edge.tier === "secondary")
    .map((edge) => edge.member ?? edge.name);
  const inMesh = saved !== null && saved.sharingMyStorage && saved.clusterEnable;
  const side = inMesh ? "shared" : wasOn ? "kindashared" : null;
  const flip = (next: boolean) => {
    if (!next && wasOn) setAsking(true);
    else form.set("sharingLocally", next);
  };
  return (
    <PaneSection data-section="local-share" title={t("panes.mesh.local.title")}>
      <Group>
        {unnamed && form.ready && <NeedsNameRow why={t("localShare.needsName")} />}
        <SwitchRow
          id={id}
          title={t("panes.mesh.local.switch")}
          option="sharingLocally"
          why={heldWhy(form.fixed, "sharingLocally", unnamed && !form.locked && form.ready ? t("localShare.needsName") : undefined)}
          checked={on}
          disabled={form.locked || !form.ready || form.fixed || unnamed}
          onCheckedChange={flip}
        />
        <Row data-local-gateways={gateways.length}>
          <RowText title={t("panes.mesh.local.gateways")} />
          <RowValue className={gateways.length > 0 ? "text-ok" : undefined}>
            {gateways.length > 0 ? gateways.join(", ") : t("panes.mesh.local.none")}
          </RowValue>
        </Row>
        <Row last data-side-user={side ?? "none"}>
          <RowText title={t("panes.mesh.local.runsAs")} />
          <RowValue className="font-mono">{side ?? t("panes.mesh.local.runsAsNone")}</RowValue>
        </Row>
      </Group>
      <GroupCaption>
        {t("panes.mesh.local.caption")} <HelpLink entry="storage-modes" />
      </GroupCaption>
      {asking && (
        <LocalShareOff
          onKeep={() => setAsking(false)}
          onOff={() => {
            setAsking(false);
            form.set("sharingLocally", false);
          }}
        />
      )}
    </PaneSection>
  );
}
