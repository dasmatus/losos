import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useT } from "@/lib/i18n-react";
import { StepText } from "./parts";
import type { Platform } from "./TrustCommand";

/** Which device this is, and what to do on it. */
export function TrustPlatform({ value, onChange }: { value: Platform; onChange: (next: Platform) => void }) {
  const t = useT();
  const words = { unix: "wizard.trust.quick.bodyUnix", windows: "wizard.trust.quick.bodyWindows", phone: "wizard.trust.quick.bodyPhone" } as const;
  return (
    <>
      <ToggleGroup
        variant="outline"
        className="wizard-pick w-fit"
        aria-label={t("wizard.trust.quick.osLabel")}
        value={value}
        onValueChange={(next) => {
          if (next === "unix" || next === "windows" || next === "phone") onChange(next);
        }}
      >
        <ToggleGroupItem value="unix">{t("wizard.trust.quick.unix")}</ToggleGroupItem>
        <ToggleGroupItem value="windows">{t("wizard.trust.quick.windows")}</ToggleGroupItem>
        <ToggleGroupItem value="phone">{t("wizard.trust.quick.phone")}</ToggleGroupItem>
      </ToggleGroup>
      <StepText>{t(words[value])}</StepText>
    </>
  );
}
