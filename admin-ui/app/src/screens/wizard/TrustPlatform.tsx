import * as React from "react";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useT } from "@/lib/i18n-react";
import { StepText } from "./parts";

enum Platform {
  Windows = "windows",
  Mac = "mac",
  Linux = "linux",
  Phone = "phone",
}

/** Where this page is being read: the default only, the owner can switch. */
function detectPlatform(): Platform {
  const ua = navigator.userAgent;
  if (/iPhone|iPad|iPod|Android/i.test(ua)) return Platform.Phone;
  if (/Windows/i.test(ua)) return Platform.Windows;
  return /Mac OS X/i.test(ua) ? Platform.Mac : Platform.Linux;
}

/** Which device this is, how to check the file against the box's own
 *  screen on it, and how to add it. The page shows no fingerprint: it came
 *  the same way as the file, so it cannot vouch for it. */
export function TrustPlatform({ children }: { children: React.ReactNode }) {
  const t = useT();
  const [platform, setPlatform] = React.useState<Platform>(detectPlatform);
  return (
    <>
      <ToggleGroup
        variant="outline"
        className="wizard-pick w-fit"
        aria-label={t("wizard.trust.osLabel")}
        value={platform}
        onValueChange={(next) => {
          const picked = Object.values(Platform).find((one) => one === next);
          if (picked !== undefined) setPlatform(picked);
        }}
      >
        {Object.values(Platform).map((one) => (
          <ToggleGroupItem key={one} value={one}>
            {t(`wizard.trust.os.${one}`)}
          </ToggleGroupItem>
        ))}
      </ToggleGroup>
      {children}
      <div className="flex flex-col gap-3" data-testid="trust-steps">
        <StepText className="break-words">{t(`wizard.trust.check.${platform}`)}</StepText>
        <StepText className="font-semibold">{t("wizard.trust.match")}</StepText>
        <StepText>{t(`wizard.trust.add.${platform}`)}</StepText>
      </div>
    </>
  );
}
