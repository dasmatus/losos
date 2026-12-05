/* Appearance: the Liquid Glass slider. Kept on this device (settings.ts).
 * On Apple it follows the system unless the person sets it here, and
 * Reduce Transparency turns the blur off (settings.ts glassLevel). The
 * level drives Opaline's blur everywhere (App.tsx's provider) and the
 * native vibrancy under the window on macOS (glue.setGlass). */

import { useT } from "@/lib/i18n-react";
import { Action, Level, Note, Panel } from "../kit";
import { useApple, useReduceTransparency } from "../platform";
import { glassLevel, saveSettings, useSettings } from "../settings";

export function Appearance({ onSignOut }: { onSignOut: () => void }) {
  const t = useT();
  const settings = useSettings();
  const apple = useApple();
  const reduceTransparency = useReduceTransparency();
  const level = glassLevel(settings, { apple, reduceTransparency });
  const system = apple && !settings.glassOverride;
  const reduced = apple && reduceTransparency;
  return (
    <div className="flex flex-col gap-4">
      <Panel title={t("native.glass.title")}>
        {!apple && <Note>{t("native.glass.detail")}</Note>}
        {system && !reduced && <Note>{t("native.glass.following", { percent: level })}</Note>}
        {reduced && <Note>{t("native.glass.reduced")}</Note>}
        <div className="flex items-center gap-3">
          <Level
            value={level}
            label={t("native.glass.label", { percent: level })}
            onValueChange={(value) => saveSettings({ glass: value, glassOverride: true })}
          />
          <span className="numeric w-10 text-right text-[13px] text-muted tabular-nums">{level}%</span>
        </div>
        {apple && (
          <Action
            disabled={!settings.glassOverride}
            onClick={() => saveSettings({ glassOverride: false })}
          >
            {t("native.glass.system")}
          </Action>
        )}
      </Panel>
      <Action onClick={onSignOut}>{t("native.signOut")}</Action>
    </div>
  );
}
