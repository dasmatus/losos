import * as React from "react";
import { toast } from "@/components/ui/toast";
import type { HandbookEntry } from "@/lib/handbook";
import { useT } from "@/lib/i18n-react";

enum Recording {
  /** A press this short was a slip, not a message. */
  ShortestMs = 700,
}

export interface Voice {
  blob: Blob;
  /** With the ending of its type, so a player knows it by its name too. */
  name: string;
  durationMs: number;
}

/** The microphone of an input bar: `toggle` starts a recording, or ends it
 *  and hands it to `onVoice`. */
export function useVoice(onVoice: (voice: Voice) => void, help: HandbookEntry): { recording: boolean; toggle: () => Promise<void> } {
  const t = useT();
  const [recorder, setRecorder] = React.useState<MediaRecorder | null>(null);
  const done = React.useRef(onVoice);
  done.current = onVoice;
  const running = React.useRef<MediaRecorder | null>(null);
  // Leaving the page or the issue drops the recording and the microphone.
  React.useEffect(
    () => () => {
      const left = running.current;
      if (left === null) return;
      left.onstop = null;
      left.stop();
      for (const track of left.stream.getTracks()) track.stop();
    },
    [],
  );

  const toggle = async (): Promise<void> => {
    if (recorder !== null) {
      recorder.stop();
      return;
    }
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      const ogg = MediaRecorder.isTypeSupported("audio/ogg;codecs=opus");
      const type = ogg ? "audio/ogg" : "audio/webm";
      const next = new MediaRecorder(stream, { mimeType: ogg ? "audio/ogg;codecs=opus" : type });
      const chunks: Blob[] = [];
      const started = Date.now();
      next.ondataavailable = (event) => chunks.push(event.data);
      next.onstop = () => {
        for (const track of stream.getTracks()) track.stop();
        running.current = null;
        setRecorder(null);
        const durationMs = Date.now() - started;
        if (durationMs < Recording.ShortestMs) return;
        done.current({ blob: new Blob(chunks, { type }), name: `${t("chat.composer.voiceName")}.${ogg ? "ogg" : "webm"}`, durationMs });
      };
      next.start();
      running.current = next;
      setRecorder(next);
    } catch {
      toast.error(t("chat.composer.noMic"), undefined, { help });
    }
  };

  return { recording: recorder !== null, toggle };
}
