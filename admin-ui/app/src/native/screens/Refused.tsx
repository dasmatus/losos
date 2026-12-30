import { Rich, useT } from "@/lib/i18n-react";
import { called } from "../boxes";
import { Action, Actions, Name, Note, Say } from "../kit";
import { Going } from "./Going";
import type { Step } from "./use-connect";

/** Why the box did not open, and the two ways on. A box that never answered
 *  keeps the connection's own words in the tooltip. */
export function Refused({
  step,
  asking,
  onAgain,
  onOthers,
}: {
  step: Extract<Step, { kind: "changed" | "refused" }>;
  asking: boolean;
  onAgain: () => void;
  onOthers: () => void;
}) {
  const t = useT();
  const name = <Name>{called(step.url)}</Name>;
  const silent = step.kind === "refused" && step.silent;
  return (
    <section aria-label={t("native.connect.title")} role="alert">
      {silent ? (
        <Say more={`${t("native.connect.check")} ${step.said}`}>
          <Rich k="native.connect.silent" vars={{ name }} />
        </Say>
      ) : (
        <Say>
          <Rich k={step.kind === "changed" ? "native.cert.other" : "native.connect.shut"} vars={{ name }} />
        </Say>
      )}
      {step.kind === "changed" && <Note tone="bad">{t("native.cert.changed")}</Note>}
      {step.kind === "refused" && !step.silent && <Note tone="bad">{step.said}</Note>}
      <Actions>
        <Action primary disabled={asking} onClick={onAgain}>
          <Going on={asking}>{t("native.connect.retry")}</Going>
        </Action>
        <Action disabled={asking} onClick={onOthers}>
          {t("native.connect.others")}
        </Action>
      </Actions>
    </section>
  );
}
