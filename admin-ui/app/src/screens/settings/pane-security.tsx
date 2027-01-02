import * as React from "react";
import { NoTpmNotice, runsWithoutTpm } from "@/components/no-tpm-notice";
import { useT } from "@/lib/i18n-react";
import { heldWhy } from "./held-link";
import { Group, GroupCaption, PaneSection, SwitchRow } from "./rows";
import type { SettingsForm } from "./use-settings-form";

/* The three extra protections, and what each one costs.
 *
 * Every switch here is off when a box arrives, and the pane exists because
 * before it there was no way to turn any of them on. This box has no shell
 * and no remote login, so an option that is not on this screen is not merely
 * off — it is unreachable. That made all three dead settings on every box
 * anyone installed.
 *
 * They stay three switches rather than one "extra protection" slider because
 * their costs are unrelated and only one of them is free-ish. A single control
 * would let somebody accept a halved processor while reaching for a locked USB
 * port. Each row therefore says its cost in the detail line, not in a footnote
 * — the cost IS the decision.
 *
 * House style, same as every other pane: no emoji, nothing names a container
 * runtime, and every change here waits for the Apply bar like all the rest.
 * Nothing on this screen takes effect until the box rebuilds.
 *
 * Above the three sits the one protection no switch can add: a box the
 * installer put in keyfile mode says here that its disk key is on the boot
 * partition. The installer decided that, so the notice offers a page to read
 * and not a control.
 */

export function SecurityPane({ form }: { form: SettingsForm }) {
  const t = useT();
  const mallocId = React.useId();
  const nosmtId = React.useId();
  const usbguardId = React.useId();
  const disabled = form.locked || !form.ready || form.fixed;

  return (
    <PaneSection title={t("panes.security.group")}>
      {runsWithoutTpm(form.options) && <NoTpmNotice className="mb-5" />}
      <Group>
        <SwitchRow
          id={usbguardId}
          option="hardening.usbguard"
          title={t("panes.security.usbguard.title")}
          description={t("panes.security.usbguard.detail")}
          why={heldWhy(form.fixed, "hardening.usbguard")}
          checked={form.draft?.hardeningUsbguard ?? false}
          disabled={disabled}
          onCheckedChange={(next) => form.set("hardeningUsbguard", next)}
        />
        <SwitchRow
          id={mallocId}
          option="hardening.malloc"
          title={t("panes.security.malloc.title")}
          description={t("panes.security.malloc.detail")}
          why={heldWhy(form.fixed, "hardening.malloc")}
          checked={form.draft?.hardeningMalloc ?? false}
          disabled={disabled}
          onCheckedChange={(next) => form.set("hardeningMalloc", next)}
        />
        <SwitchRow
          id={nosmtId}
          option="hardening.nosmt"
          title={t("panes.security.nosmt.title")}
          description={t("panes.security.nosmt.detail")}
          why={heldWhy(form.fixed, "hardening.nosmt")}
          checked={form.draft?.hardeningNosmt ?? false}
          disabled={disabled}
          onCheckedChange={(next) => form.set("hardeningNosmt", next)}
          last
        />
      </Group>
      <GroupCaption>{t("panes.security.caption")}</GroupCaption>
    </PaneSection>
  );
}
