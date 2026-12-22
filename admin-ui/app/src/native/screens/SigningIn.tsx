import { Spinner } from "@/components/ui/progress";
import { useT } from "@/lib/i18n-react";
import { Action, Note, Panel } from "../kit";
import type { Entering } from "./use-enter";

/** Between the certificate and LosOS Login: what `losos` is doing, or why
 *  it stopped and the ways on. */
export function SigningIn({ entering }: { entering: Entering }) {
  const t = useT();
  const { stage, url } = entering;
  if (stage === null) return null;
  const host = url.replace(/^https?:\/\//, "");
  return (
    <div className="mx-auto flex w-full max-w-md flex-col gap-4 p-6">
      {stage.kind === "stuck" ? (
        <Panel title={t("native.enter.stuck")}>
          <Note tone="bad">{stage.said}</Note>
          <div className="flex flex-wrap gap-2">
            <Action onClick={entering.leave}>{t("native.cert.back")}</Action>
            <Action onClick={entering.without}>{t("native.enter.without")}</Action>
            <Action primary onClick={entering.again}>
              {t("native.enter.again")}
            </Action>
          </div>
        </Panel>
      ) : (
        <Panel title={t("native.enter.title")}>
          <p role="status" className="flex items-center gap-2.5 text-sm">
            <Spinner size={16} />
            {stage.kind === "getting" ? t("native.enter.getting") : t("native.enter.signing", { url: host })}
          </p>
        </Panel>
      )}
    </div>
  );
}
