import type { ReactNode } from "react";
import { buttonVariants } from "@/components/ui/button";
import { FoldsContext } from "@/components/ui/folds-context";
import { Step, Steps, type StepState } from "@/components/ui/steps";
import { KeylineIcon } from "@/lib/icon";
import type { MessageKey } from "@/lib/i18n";
import { useT } from "@/lib/i18n-react";
import { optionPage, type Gateway } from "@/lib/managed";
import { cn } from "@/lib/utils";
import { SquareArrowOutUpRight } from "@keyline-icons/react";
import { isStockName } from "./mesh-names";
import { PaneSection } from "./rows";
import type { SettingsForm } from "./use-settings-form";

/* The Mesh page of a box a gateway manages. The switches are on the gateway,
 * so the page says how far the box is and opens the one that is next. */

const said: Record<StepState, MessageKey> = {
  done: "meshSteps.done",
  now: "meshSteps.now",
  later: "meshSteps.later",
};

function OnGateway({ gateway, option, quiet, children }: { gateway: Gateway; option: string; quiet?: boolean; children: ReactNode }) {
  return (
    <a
      href={optionPage(gateway, option)}
      target="_blank"
      rel="noreferrer"
      data-opens={option}
      className={cn(buttonVariants({ variant: quiet === true ? "secondary" : "primary" }), "h-auto min-h-9 py-1.5 whitespace-normal no-underline")}
    >
      {children}
      <KeylineIcon icon={SquareArrowOutUpRight} size={15} strokeWidth={1.75} aria-hidden="true" />
    </a>
  );
}

export function MeshSteps({ gateway, form }: { gateway: Gateway; form: SettingsForm }) {
  const t = useT();
  const saved = form.saved;
  if (saved === null) return null;
  const { name } = gateway;
  const joined = saved.clusterEnable;
  const unnamed = !joined && isStockName(saved.hostName);
  const lending = joined && saved.shareCompute;
  const hours = { start: saved.computeWindowStart, end: saved.computeWindowEnd };
  const join: StepState = joined ? "done" : "now";
  const lend: StepState = lending ? "done" : joined ? "now" : "later";
  return (
    <Steps label={t("meshSteps.label")}>
      <Step number={1} name="connect" state="done" said={t(said.done)} title={t("meshSteps.connected", { name })} text={t("meshSteps.connected.text", { name })} />
      <Step
        number={2}
        name="join"
        state={join}
        said={t(said[join])}
        title={t(joined ? "meshSteps.joined" : "meshSteps.join")}
        text={t(joined ? "meshSteps.joined.text" : unnamed ? "meshSteps.name.text" : "meshSteps.join.text", { name })}
      >
        {!joined && (
          <OnGateway gateway={gateway} option={unnamed ? "hostName" : "cluster.enable"}>
            {t(unnamed ? "meshSteps.name.open" : "meshSteps.join.open", { name })}
          </OnGateway>
        )}
      </Step>
      <Step
        number={3}
        name="lend"
        state={lend}
        said={t(said[lend])}
        title={lending ? t("meshSteps.lending", hours) : t("meshSteps.lend")}
        text={lending ? undefined : joined ? t("meshSteps.lend.text", hours) : t("meshSteps.lend.later")}
      >
        {joined && (
          <OnGateway gateway={gateway} option={lending ? "cluster.computeWindow.start" : "cluster.shareCompute"} quiet={lending}>
            {t(lending ? "meshSteps.lending.open" : "meshSteps.join.open", { name })}
          </OnGateway>
        )}
      </Step>
    </Steps>
  );
}

/** Everything else of the page in one fold, its sections flat inside. */
export function MeshDetails({ children }: { children: ReactNode }) {
  const t = useT();
  return (
    <PaneSection title={t("meshSteps.details")} closed data-testid="mesh-details">
      <FoldsContext.Provider value={null}>{children}</FoldsContext.Provider>
    </PaneSection>
  );
}
