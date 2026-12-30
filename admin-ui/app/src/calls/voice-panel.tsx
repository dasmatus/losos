/* The voice changer over a call: one choice, heard by everyone in the call
 * and remembered for the next. */


import { useT } from "@/lib/i18n-react";
import { VOICE_PRESETS, type VoicePreset } from "./voice-changer";
import { Hint } from "@/components/hint";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { CallPanel } from "./call-panel";

export interface VoicePanelProps {
  voice: VoicePreset;
  busy: boolean;
  onChoose(preset: VoicePreset): void;
  onClose(): void;
}

export function VoicePanel(p: VoicePanelProps) {
  const t = useT();
  return (
    <CallPanel
      title={t("calls.voice.title")}
      hint={<>{t("calls.voice.intro")} {t("calls.voice.note")}</>}
      onClose={p.onClose}
      data-voice-panel=""
    >
      <ToggleGroup
        aria-label={t("calls.voice.title")}
        value={p.voice}
        onValueChange={(next) => p.onChoose(next as VoicePreset)}
        className="grid w-full grid-cols-2 gap-2 border-0 bg-transparent p-0 sm:grid-cols-3"
      >
        {VOICE_PRESETS.map((preset) => (
          <Hint key={preset} text={t(`calls.voice.${preset}.detail`)} focusable={false} forward>
            <ToggleGroupItem
              value={preset}
              data-voice={preset}
              disabled={p.busy}
              className="h-auto w-full justify-start rounded-card border border-line px-3 py-2 text-[14px] text-muted data-[state=on]:border-accent data-[state=on]:bg-accent-wash data-[state=on]:shadow-none"
            >
              {t(`calls.voice.${preset}`)}
            </ToggleGroupItem>
          </Hint>
        ))}
      </ToggleGroup>
    </CallPanel>
  );
}
