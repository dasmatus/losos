import { Hint } from "@/components/hint";
import { useGateway } from "@/lib/managed";
import { KeylineIcon } from "@/lib/icon";
import { useT } from "@/lib/i18n-react";
import type { SettingsPaneId } from "./panes";
import { SquareArrowOutUpRight, Lock } from "@keyline-icons/react";

/** Above a pane whose options the edge gateway sets: who sets them, and the
 *  way to its page. */
export function ManagedStrip({ pane }: { pane: SettingsPaneId }) {
  const t = useT();
  const gateway = useGateway();
  if (gateway === null) return null;
  return (
    <div
      data-testid="managed-strip"
      className="mb-4 flex flex-wrap items-center gap-x-3 gap-y-2 rounded-card border border-line bg-surface px-3.5 py-2.5 text-[13.5px] text-ink shadow-card"
    >
      <KeylineIcon icon={Lock} size={17} strokeWidth={1.5} className="shrink-0 text-accent" aria-hidden="true" />
      <Hint text={t("managed.strip.hint")}>
        <p className="min-w-0 flex-1 basis-56">{t(pane === "users" ? "gatewayPeople.strip" : "managed.strip", { name: gateway.name })}</p>
      </Hint>
      <a
        href={pane === "users" ? gateway.people : gateway.page}
        target="_blank"
        rel="noreferrer"
        className="inline-flex items-center gap-1.5 font-medium text-accent underline-offset-4 hover:underline"
      >
        {t("managed.strip.change")}
        <KeylineIcon icon={SquareArrowOutUpRight} size={14} strokeWidth={1.75} aria-hidden="true" />
      </a>
    </div>
  );
}
