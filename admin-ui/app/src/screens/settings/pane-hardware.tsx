import * as React from "react";
import { useT } from "@/lib/i18n-react";
import { heldWhy } from "./held-link";
import { Group, GroupCaption, PaneSection, SwitchRow } from "./rows";
import type { SettingsForm } from "./use-settings-form";

/* One switch, and it is honest about being one switch.
 *
 * There is exactly one hardware knob this box exposes. A pane that padded it
 * out with read-only specifications would be inventing a place for numbers
 * nothing here can measure — the box reports no processor, no memory and no
 * temperature over the admin API, and a row that said "unknown" four times
 * would be worse than a short pane.
 */

export function HardwarePane({ form }: { form: SettingsForm }) {
  const t = useT();
  const gpuId = React.useId();
  const disabled = form.locked || !form.ready || form.fixed;

  return (
    <PaneSection title={t("panes.hardware.graphics")}>
      <Group>
        <SwitchRow
          id={gpuId}
          option="gpu.enable"
          title={t("panes.hardware.gpu.title")}
          description={t("panes.hardware.gpu.detail")}
          why={heldWhy(form.fixed, "gpu.enable")}
          checked={form.draft?.gpuEnable ?? false}
          disabled={disabled}
          onCheckedChange={(next) => form.set("gpuEnable", next)}
          last
        />
      </Group>
      <GroupCaption>{t("panes.hardware.caption")}</GroupCaption>
    </PaneSection>
  );
}
