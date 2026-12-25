import * as React from "react";
import { toast } from "@/components/ui/toast";
import { chatDocument } from "@/chat/document";
import { Handover } from "@/chat/handover";
import { useMe } from "@/lib/api";
import { useT } from "@/lib/i18n-react";
import { useDoNotDisturb } from "@/lib/notification-center";
import { AnswerFrame } from "./answer-frame";
import type { Answer } from "./answer-link";
import { CallerPicture } from "./caller-picture";
import { recordMissed } from "./missed";
import { type Ring, declineRing, dropRing, useRingOver, useRings } from "./rings";
import { RingingCard } from "./ringing-card";

/** Calls on a page that is not LosOS Chat's: each shell mounts this once.
 *  A document of chat's rings by itself (chat/calls.tsx). */
export default function IncomingCalls() {
  const me = useMe();
  return me === null || me.name === null || chatDocument() ? null : <Incoming key={me.name} />;
}

function Incoming() {
  const t = useT();
  const rings = useRings();
  const held = useDoNotDisturb();
  const [answered, setAnswered] = React.useState<{ answer: Answer; release: () => void } | null>(null);
  const taking = React.useRef(false);
  useRingOver((ring, missed) => {
    if (missed && ring !== undefined) recordMissed(ring, t);
  });

  const accept = (ring: Ring, video: boolean): void => {
    if (taking.current) return;
    taking.current = true;
    void Handover.take()
      .then((release) => {
        if (release === null) {
          toast.error(t("calls.busy"), t("calls.busyDetail"), { help: "calls" });
          return;
        }
        dropRing(ring.call);
        setAnswered({ answer: { room: ring.room, call: ring.call, video }, release });
      })
      .finally(() => {
        taking.current = false;
      });
  };
  const done = (): void => {
    // The frame has stopped its Matrix client: the chat tabs may start theirs.
    setAnswered(null);
    answered?.release();
  };

  const ring = answered === null && !held ? rings[0] : undefined;
  return (
    <>
      {ring !== undefined ? (
        <RingingCard
          key={ring.call}
          call={ring.call}
          caller={ring.callerName}
          avatar={<CallerPicture id={ring.caller} name={ring.callerName} size="lg" className="size-20 text-2xl" />}
          room={ring.roomName}
          video={ring.video}
          onAccept={(video) => accept(ring, video)}
          onDecline={() => declineRing(ring.call)}
        />
      ) : null}
      {answered !== null ? <AnswerFrame key={answered.answer.call} answer={answered.answer} onDone={done} /> : null}
    </>
  );
}
