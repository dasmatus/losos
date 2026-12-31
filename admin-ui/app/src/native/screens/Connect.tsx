/* Connect: which box, the box's certificate when it is its own, then the
 * sign-in with `losos` (use-enter.ts), which ends at the box or at Set up.
 * An app just started goes straight to the box opened last (use-straight.ts).
 * There is no screen to wait on: boxes that answer join the one shown. */

import * as React from "react";

import { called, useBoxes } from "../boxes";
import type { View } from "../desk";
import { Certificate } from "./Certificate";
import { Find } from "./Find";
import { Person } from "./Person";
import { Refused } from "./Refused";
import { SigningIn } from "./SigningIn";
import { Straight } from "./Straight";
import { Type } from "./Type";
import { useConnect } from "./use-connect";
import { useEnter } from "./use-enter";
import { useStraight } from "./use-straight";

export function Connect({ last }: { last: View }) {
  const canvas = React.useRef<HTMLCanvasElement>(null);
  const entering = useEnter(last);
  const known = useBoxes(last.url ?? last.straight);
  const [address, setAddress] = React.useState(last.url === null ? "" : called(last.url));
  const connecting = useConnect(entering, canvas);
  const { step, asking, move, connect, trust } = connecting;
  const straight = useStraight(last.straight, connecting, entering);

  const again = () => {
    known.look();
    move({ kind: "start" });
  };
  const back = () => move({ kind: "start" });
  const { edge } = known;
  /** What the lists offer: the boxes, then the edge for all of its own. */
  const choices = [
    ...known.boxes.map(({ url }) => ({ value: url, label: called(url) })),
    ...(edge === null ? [] : [{ value: edge.url, label: edge.name }]),
  ];
  const pick = (url: string) => (url === edge?.url ? move({ kind: "person" }) : void connect(url));

  const screen = () => {
    if (straight !== null) return <Straight url={straight} asking={asking !== null} onOther={() => connecting.leave({ kind: "type" })} />;
    if (entering.stage !== null) return <SigningIn entering={entering} />;
    if (step.kind === "certificate") return <Certificate probe={step.probe} onSame={() => trust(step.probe)} onBack={back} />;
    if (step.kind === "changed" || step.kind === "refused") {
      return <Refused step={step} asking={asking !== null} onAgain={() => void connect(step.url)} onOthers={again} />;
    }
    // Someone who has begun to type keeps the field, whoever answers.
    const untyped = step.kind === "start" && (address === "" || last.url !== null);
    if (edge !== null && (step.kind === "person" || (untyped && known.fresh))) {
      return (
        <Person
          edge={edge}
          others={choices.filter((choice) => choice.value !== edge.url)}
          asking={asking !== null}
          onOpen={(url) => void connect(url)}
          onOther={() => move({ kind: "type" })}
        />
      );
    }
    if (untyped && known.boxes.length > 0) {
      return <Find boxes={known.boxes} choices={choices} asking={asking} onOpen={pick} onOther={() => move({ kind: "type" })} />;
    }
    return (
      <Type
        address={address}
        onAddress={setAddress}
        choices={choices}
        looking={known.looking}
        asking={asking}
        onOpen={pick}
        onLook={last.typed === true ? null : known.look}
      />
    );
  };

  return (
    <>
      {screen()}
      <canvas ref={canvas} hidden className="wizard-wipe" aria-hidden="true" />
    </>
  );
}
