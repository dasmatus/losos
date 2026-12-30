import { Rich, useT } from "@/lib/i18n-react";
import { WaitCells } from "@/screens/wizard/parts";
import { called } from "../boxes";
import { Action, Actions, Name, Note, Say } from "../kit";
import type { Entering } from "./use-enter";

/** Between the certificate and LosOS Login: what `losos` is doing, or why
 *  it stopped and the ways on. */
export function SigningIn({ entering }: { entering: Entering }) {
  const t = useT();
  const { stage, url } = entering;
  if (stage === null) return null;
  if (stage.kind === "stuck") {
    return (
      <section aria-label={t("native.enter.title")}>
        <Say>{t("native.enter.stuck")}</Say>
        <Note tone="bad">{stage.said}</Note>
        <Actions>
          <Action primary onClick={entering.again}>
            {t("native.enter.again")}
          </Action>
          <Action onClick={entering.without}>{t("native.enter.without")}</Action>
          <Action onClick={entering.leave}>{t("native.cert.back")}</Action>
        </Actions>
      </section>
    );
  }
  return (
    <section role="status" aria-label={t("native.enter.title")}>
      <Say>
        <Rich k="native.enter.signing" vars={{ name: <Name>{called(url)}</Name> }} />
      </Say>
      {stage.kind === "getting" && <Note>{t("native.enter.getting")}</Note>}
      <div className="mt-6">
        <WaitCells />
      </div>
    </section>
  );
}
