import * as React from "react";
import { usePins } from "@/components/pins-dialog";
import type { Pin } from "@/lib/api";
import { Pace } from "@/lib/deployed";
import { viewPin, type PinView } from "@/lib/pin-view";
import { pinsOpenPorts } from "@/lib/pins";
import { useDeployed } from "@/lib/use-deployed";

/** The pins with where each opens now. What the box runs is asked for, and
 *  kept fresh, only while a pin needs it. */
export function usePinViews(): readonly { pin: Pin; view: PinView }[] {
  const { pins, names } = usePins();
  const deployed = useDeployed(pinsOpenPorts(pins) ? Pace.Sidebar : null);
  return React.useMemo(
    () =>
      pins.flatMap((pin) => {
        const view = viewPin(pin, deployed, names);
        return view === null ? [] : [{ pin, view }];
      }),
    [pins, names, deployed],
  );
}
