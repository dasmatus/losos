import { AppActionsSlot, AppSyncSlot } from "@/components/app-slots";
import { inLososApp } from "@/lib/desktop-app";
import { useT } from "@/lib/i18n-react";
import { Group, PaneSection } from "./rows";

/* What the LosOS app adds to the box's settings, first on Your account and
 * never folded: keeping files on this device, setting this computer up and
 * going to another box. The app draws the rows itself. While it has none, as
 * on a Mac with syncing off, styles/app-section.css hides all of it. */
export function AppSection() {
  const t = useT();
  if (!inLososApp()) return null;
  return (
    <div data-losos-app-section="" data-testid="app-options" className="mb-6">
      <PaneSection title={t("account.app.title")}>
        <Group>
          <AppSyncSlot />
          <AppActionsSlot />
        </Group>
      </PaneSection>
    </div>
  );
}
