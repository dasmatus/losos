/* Connect: which box, the box's certificate when it is its own, then the
 * sign-in with `losos` (use-enter.ts), which ends at the box or at Set up.
 * There is no screen to wait on: boxes that answer join the one shown. */

import * as React from "react";

import { called, useBoxes } from "../boxes";
import type { View } from "../desk";
import { Certificate } from "./Certificate";
import { Find } from "./Find";
import { Refused } from "./Refused";
import { SigningIn } from "./SigningIn";
import { Type } from "./Type";
import { useConnect } from "./use-connect";
import { useEnter } from "./use-enter";

export function Connect({ last }: { last: View }) {
  const canvas = React.useRef<HTMLCanvasElement>(null);
  const entering = useEnter(last);
  const known = useBoxes(last.url);
  const [address, setAddress] = React.useState(last.url === null ? "" : called(last.url));
  const { step, asking, move, connect, trust } = useConnect(entering, canvas);

  const again = () => {
    known.look();
    move({ kind: "start" });
  };
  const back = () => move({ kind: "start" });

  const screen = () => {
    if (entering.stage !== null) return <SigningIn entering={entering} />;
    if (step.kind === "certificate") return <Certificate probe={step.probe} onSame={() => trust(step.probe)} onBack={back} />;
    if (step.kind === "changed" || step.kind === "refused") {
      return <Refused step={step} asking={asking !== null} onAgain={() => void connect(step.url)} onOthers={again} />;
    }
    // Someone who has begun to type keeps the field, whoever answers.
    if (step.kind === "start" && known.boxes.length > 0 && (address === "" || last.url !== null)) {
      return <Find boxes={known.boxes} asking={asking} onOpen={(url) => void connect(url)} onOther={() => move({ kind: "type" })} />;
    }
    return (
      <Type
        address={address}
        onAddress={setAddress}
        boxes={known.boxes}
        looking={known.looking}
        asking={asking}
        onOpen={(url) => void connect(url)}
        onLook={known.look}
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
