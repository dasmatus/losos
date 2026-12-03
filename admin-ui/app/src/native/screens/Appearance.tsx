/* Appearance: the Liquid Glass slider. Kept on this device (settings.ts);
 * the level drives Opaline's blur everywhere (App.tsx's provider) and the
 * native vibrancy under the window on macOS (glue.setGlass). */

import { useT } from "@/lib/i18n-react";
import { Action, Level, Note, Panel } from "../kit";
import { saveSettings, useSettings } from "../settings";

export function Appearance({ onSignOut }: { onSignOut: () => void }) {
  const t = useT();
  const { glass } = useSettings();
  return (
    <div className="flex flex-col gap-4">
      <Panel title={t("native.glass.title")}>
        <Note>{t("native.glass.detail")}</Note>
        <div className="flex items-center gap-3">
          <Level
            value={glass}
            label={t("native.glass.label", { percent: glass })}
            onValueChange={(value) => saveSettings({ glass: value })}
          />
          <span className="numeric w-10 text-right text-[13px] text-muted tabular-nums">{glass}%</span>
        </div>
      </Panel>
      <Action onClick={onSignOut}>{t("native.signOut")}</Action>
    </div>
  );
}
