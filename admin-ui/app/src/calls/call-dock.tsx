/* The floating dock of round controls at the bottom of a call: mute,
 * camera, background, screen share, extra actions, and hang up. */

import * as React from "react";
import { CameraOff, Mic, MicOff, MonitorOff, MonitorSpeaker, PaintBucket, PhoneOff, Video as VideoIcon } from "@keyline-icons/react";

import { useT } from "@/lib/i18n-react";
import { CallControl } from "./parts";

export interface CallDockProps {
  micOff: boolean;
  cameraOff: boolean;
  sharing: boolean;
  background: "black" | "real";
  onMic(): void;
  onCamera(): void;
  onShare(): void;
  onBackground(): void;
  onLeave(): void;
  actions?: React.ReactNode;
}

export function CallDock(p: CallDockProps) {
  const t = useT();
  return (
    <div className="mx-auto flex flex-wrap items-center justify-center gap-2.5 rounded-full border border-line bg-surface/95 px-4 py-2.5 shadow-pop backdrop-blur-md">
      <CallControl
        label={p.micOff ? t("calls.unmute") : t("calls.mute")}
        pressed={p.micOff}
        icon={p.micOff ? MicOff : Mic}
        onClick={p.onMic}
      />
      <CallControl
        label={p.cameraOff ? t("calls.cameraOn") : t("calls.cameraOff")}
        pressed={p.cameraOff}
        icon={p.cameraOff ? CameraOff : VideoIcon}
        onClick={p.onCamera}
      />
      <CallControl
        label={p.background === "black" ? t("calls.backgroundShow") : t("calls.backgroundHide")}
        pressed={p.background === "black"}
        icon={PaintBucket}
        onClick={p.onBackground}
      />
      <CallControl
        label={p.sharing ? t("calls.shareStop") : t("calls.share")}
        pressed={p.sharing}
        icon={p.sharing ? MonitorOff : MonitorSpeaker}
        onClick={p.onShare}
      />
      {p.actions}
      <CallControl label={t("calls.hangUp")} icon={PhoneOff} onClick={p.onLeave} variant="destructive" />
    </div>
  );
}
