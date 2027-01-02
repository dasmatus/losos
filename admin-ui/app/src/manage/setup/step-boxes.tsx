import * as React from "react";
import { boxes } from "@/graph/manage/boxes";
import type { ManagedBox } from "@/graph/manage/boxes-types";
import { useT } from "@/lib/i18n-react";
import { ReadoutRow, StepActions, StepHead, StepText, WaitCells } from "@/screens/wizard/parts";
import { NextButton } from "./next-button";

enum Pace {
  /** A box that connects says so within a few seconds. */
  LookMs = 4_000,
}

/** The boxes the gateway hears from, asked for again and again. */
function useBoxes(session: string): ManagedBox[] {
  const [found, setFound] = React.useState<ManagedBox[]>([]);
  React.useEffect(() => {
    let live = true;
    const look = (): void => {
      const show = (answer: { boxes: ManagedBox[] }): void => {
        if (live) setFound(answer.boxes);
      };
      // No answer this time: the last one stays, and the next look is soon.
      boxes({ token: session }).then(show, () => undefined);
    };
    look();
    const clock = window.setInterval(look, Pace.LookMs);
    return () => {
      live = false;
      window.clearInterval(clock);
    };
  }, [session]);
  return found;
}

/** How a box joins, and which ones are here. */
export function StepBoxes({ session, onDone }: { session: string; onDone: () => void }) {
  const t = useT();
  const found = useBoxes(session);
  return (
    <>
      <StepHead title={t("gatewaySetup.boxes.title")}>{t("gatewaySetup.boxes.lead")}</StepHead>
      <div className="wizard-ask">
        <ReadoutRow label={t("gatewaySetup.boxes.label")} data-testid="setup-boxes">
          {found.length === 0 ? (
            <>
              <StepText>{t("gatewaySetup.boxes.none")}</StepText>
              <WaitCells />
            </>
          ) : (
            <ul className="flex flex-col gap-2">
              {found.map((box) => (
                <li key={box.id} className="flex flex-wrap items-baseline gap-x-4 text-[17px] text-ink">
                  <span className="font-semibold break-all">{box.id}</span>
                  <span>{t(box.managed ? "gatewaySetup.boxes.joined" : "gatewaySetup.boxes.found")}</span>
                </li>
              ))}
            </ul>
          )}
        </ReadoutRow>
        <StepActions>
          <NextButton label={t("gatewaySetup.finish")} onClick={onDone} />
        </StepActions>
      </div>
    </>
  );
}
