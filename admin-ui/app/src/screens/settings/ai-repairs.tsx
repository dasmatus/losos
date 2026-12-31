import { HelpLink } from "@/components/ui/help-link";
import { useT } from "@/lib/i18n-react";
import { Group, GroupCaption, PaneSection, SwitchRow } from "./rows";
import { slotFor, type SiteForm } from "./site-settings";

/** Repairs with OpenCode. They stand apart from the other AI features, for
 *  the model does not run on the box. */
export function AiRepairs({ form, masterOn }: { form: SiteForm; masterOn: boolean }) {
  const t = useT();
  const enable = slotFor(form, "repair.enable");
  const automatic = slotFor(form, "repair.automatic");
  if (enable === null) return null;
  const isOn = enable.raw === "true";
  return (
    <PaneSection data-testid="ai-repairs" title={t("repairs.settings.group")} hint={t("repairs.settings.hint")}>
      <Group>
        <SwitchRow
          id="ai-repair-enable"
          option="repair.enable"
          title={t("repairs.settings.enable.title")}
          description={t(masterOn ? "settings.ai.needsMaster" : "repairs.settings.enable.detail")}
          checked={isOn}
          disabled={enable.disabled || masterOn}
          onCheckedChange={(on) => enable.set(on ? "true" : "false")}
          last={automatic === null}
        />
        {automatic !== null && (
          <SwitchRow
            id="ai-repair-automatic"
            option="repair.automatic"
            title={t("repairs.settings.automatic.title")}
            description={t(masterOn ? "settings.ai.needsMaster" : "repairs.settings.automatic.detail")}
            checked={automatic.raw === "true"}
            disabled={automatic.disabled || masterOn || !isOn}
            onCheckedChange={(on) => automatic.set(on ? "true" : "false")}
            last
          />
        )}
      </Group>
      <GroupCaption>
        <HelpLink entry="repairs" label={t("repairs.settings.help")} />
      </GroupCaption>
    </PaneSection>
  );
}
