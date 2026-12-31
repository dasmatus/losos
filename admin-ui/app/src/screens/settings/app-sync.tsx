import { AppSyncSlot } from "@/components/app-slots";
import { inLososApp } from "@/lib/desktop-app";
import { useT } from "@/lib/i18n-react";
import { Group, PaneSection } from "./rows";

/* How the LosOS app keeps this person's files on the device it runs on. The
 * app draws the rows itself. While it has none, as on a Mac with syncing off,
 * styles/app-sync.css hides the whole section. */
export function AppSyncSection() {
  const t = useT();
  if (!inLososApp()) return null;
  return (
    <div data-losos-app-section="sync">
      <PaneSection title={t("account.appSync.title")}>
        <Group>
          <AppSyncSlot />
        </Group>
      </PaneSection>
    </div>
  );
}
