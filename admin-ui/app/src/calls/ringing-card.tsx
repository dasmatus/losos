/* The card a call rings with, on any page of the box: who is calling, and
 * what to do about it as round icon buttons. While it is up it plays the
 * ringtone in one tab, and shows a desktop notice from a tab out of sight. */

import * as React from "react";
import { KeyRound, Phone, PhoneOff, Video } from "@keyline-icons/react";

import { Card } from "@/components/ui/card";
import { useT } from "@/lib/i18n-react";
import { KeylineIcon } from "@/lib/icon";
import { isPresenting } from "@/lib/presenting";
import { useDesktopRing } from "./desktop-ring";
import { CallControl, Initials } from "./parts";
import { RingAvatar } from "./ring-avatar";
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
    <div className="fixed inset-0 z-50 grid place-items-center bg-[rgb(10_14_18_/_0.45)] p-4 pb-[calc(1rem+var(--bottom-nav))] backdrop-blur-[2px]">
      <Card
        role="alertdialog"
        aria-live="assertive"
        aria-labelledby={line}
        data-ringing={p.call}
        className="flex w-[min(21rem,calc(100vw-2rem))] flex-col items-center px-6 py-7 text-center shadow-pop"
      >
        <RingAvatar pulsing tone="ok">
          {p.avatar ?? <Initials name={p.caller} />}
        </RingAvatar>
        <p id={line} className="mt-5 max-w-full truncate text-xl font-semibold tracking-tight text-ink" data-private="">
          {p.caller}
        </p>
        <p className="mt-1 text-sm text-muted">{t(p.video ? "calls.incomingVideoStatus" : "calls.incomingVoiceStatus")}</p>
        {where !== undefined ? (
          <p className="mt-0.5 max-w-full truncate text-[13px] text-muted" data-private="">
            {where}
          </p>
        ) : null}
        <p className="mt-3 inline-flex items-center gap-1.5 rounded-full border border-line bg-sunk px-2.5 py-0.5 text-[12px] text-muted">
          <KeylineIcon icon={KeyRound} size={13} className="text-accent" />
          {t("calls.encrypted")}
        </p>
        <div className="mt-6 flex items-center justify-center gap-4">
          <CallControl label={t("calls.decline")} icon={PhoneOff} variant="destructive" size="lg" onClick={p.onDecline} />
          {p.video ? (
            <CallControl
              label={t("calls.acceptVoice")}
              icon={Phone}
              size="lg"
              onClick={() => p.onAccept(false)}
            />
          ) : null}
          <CallControl
            label={t("calls.accept")}
            icon={p.video ? Video : Phone}
            variant="accept"
            size="lg"
            onClick={() => p.onAccept(p.video)}
          />
        </div>
      </Card>
    </div>
  );
}
