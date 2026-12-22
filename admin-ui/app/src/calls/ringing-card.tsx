/* The card a call rings with, on any page of the box: who is calling, and
 * what to do about it as round icon buttons. While it is up it plays the
 * ringtone in one tab, and shows a desktop notice from a tab out of sight. */

import * as React from "react";
import { KeyRound, Phone, PhoneOff, Video } from "@keyline-icons/react";

import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { isPresenting } from "@/lib/presenting";
import { useDesktopRing } from "./desktop-ring";
import { CallControl, Initials } from "./parts";
import { useRingtone } from "./ringtone";

export interface RingingProps {
  /** The call's id: one desktop notice per call, whichever tabs ring. */
  call: string;
  caller: string;
  avatar?: React.ReactNode;
  room?: string | undefined;
  video: boolean;
  onAccept(video: boolean): void;
  onDecline(): void;
}

export function RingingCard(p: RingingProps) {
  const t = useT();
  const title = t(p.video ? "calls.incomingVideo" : "calls.incomingVoice", { name: p.caller });
  const where = p.room === undefined ? undefined : t("calls.inRoom", { room: p.room });
  const line = React.useId();
  useRingtone(true);
  // No name on a notice others may see: the screen is being shared.
  const hidden = isPresenting();
  useDesktopRing(p.call, hidden ? t("calls.answerFrame") : title, hidden ? undefined : where);
  return (
    <div
      role="alertdialog"
      aria-live="assertive"
      aria-labelledby={line}
      data-ringing={p.call}
      className="fixed right-4 bottom-[calc(1rem+var(--bottom-nav))] z-50 w-[min(22rem,calc(100vw-2rem))] rounded-card border border-line bg-surface p-4 shadow-pop"
    >
      <div className="flex items-center gap-3">
        {p.avatar ?? <Initials name={p.caller} />}
        <div className="min-w-0">
          <p id={line} className="font-medium text-ink" data-private="">
            {title}
          </p>
          {where !== undefined ? <p className="truncate text-[13px] text-muted" data-private="">{where}</p> : null}
          <p className="mt-1 inline-flex items-center gap-1 text-[12px] text-muted">
            <KeylineIcon icon={KeyRound} size={13} />
            {t("calls.encrypted")}
          </p>
        </div>
      </div>
      <div className="mt-4 flex justify-end gap-3">
        <CallControl label={t("calls.decline")} icon={PhoneOff} variant="destructive" onClick={p.onDecline} />
        {p.video ? <CallControl label={t("calls.acceptVoice")} icon={Phone} onClick={() => p.onAccept(false)} /> : null}
        <CallControl label={t("calls.accept")} icon={p.video ? Video : Phone} variant="primary" onClick={() => p.onAccept(p.video)} />
      </div>
    </div>
  );
}
