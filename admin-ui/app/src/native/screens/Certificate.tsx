import { Rich, useT } from "@/lib/i18n-react";
import { called } from "../boxes";
import { groupPin, type Probe } from "../glue";
import { Action, Actions, Name, Say } from "../kit";

/** The box's own certificate, for the person to compare. */
export function Certificate({ probe, onSame, onBack }: { probe: Probe; onSame: () => void; onBack: () => void }) {
  const t = useT();
  const groups = groupPin(probe.certificate ?? "").split(" ");
  return (
    <section aria-label={t("native.cert.title")}>
      <Say more={t("native.cert.detail", { url: probe.url })}>
        <Rich k="native.cert.ask" vars={{ name: <Name>{called(probe.url)}</Name> }} />
      </Say>
      <code className="first-code">
        {groups.map((group, at) => (
          <span key={at}>{group} </span>
        ))}
      </code>
      <Actions>
        <Action primary onClick={onSame}>
          {t("native.cert.same")}
        </Action>
        <Action onClick={onBack}>{t("native.cert.no")}</Action>
      </Actions>
    </section>
  );
}
