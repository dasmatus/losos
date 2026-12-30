import { Mic, Send } from "@keyline-icons/react";
import { Button } from "@/components/ui/button";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { cn } from "@/lib/utils";

/** The microphone. While it records, the same button ends the recording. */
export function VoiceButton({ recording, locked, onClick }: { recording: boolean; locked: boolean; onClick: () => void }) {
  const t = useT();
  const held = locked && !recording;
  const name = t(recording ? "chat.composer.stopRecording" : "chat.composer.record");
  return (
    <Button
      variant="ghost"
      size="icon-sm"
      disabled={held}
      data-record-locked={held || undefined}
      className={cn(recording && "bg-crit text-surface hover:bg-crit hover:text-surface")}
      aria-label={name}
      title={held ? t("superDuperSecureMessaging.sendLocked") : name}
      onClick={onClick}
    >
      <KeylineIcon icon={Mic} className="size-4" />
    </Button>
  );
}

export function SendButton({ locked, onClick }: { locked: boolean; onClick: () => void }) {
  const t = useT();
  return (
    <Button
      variant="ghost"
      size="icon-sm"
      className="text-accent"
      aria-label={t("chat.composer.send")}
      title={t(locked ? "superDuperSecureMessaging.sendLocked" : "chat.composer.send")}
      disabled={locked}
      data-send-locked={locked || undefined}
      onClick={onClick}
    >
      <KeylineIcon icon={Send} className="size-4" />
    </Button>
  );
}
