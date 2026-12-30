/* The call's assistant, over the call: what it is doing, what it heard
 * asked and answered, what it may look at, and how to make it stop. */

import * as React from "react";
import { KeylineIcon } from "@/lib/icon";

import { Alert, AlertDescription } from "@/components/ui/alert";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { Switch } from "@/components/ui/switch";
import { CallPanel } from "@/calls/call-panel";
import { useT } from "@/lib/i18n-react";
import type { Caption, Phase } from "./agent";
import { KeyRound, VolumeOff } from "@keyline-icons/react";

export interface AgentPanelProps {
  /* What the assistant is called; LosOS is the box's own. */
  name?: string;
  /* A call of one person with the assistant: no name to say, and the
   * answer is for them alone. */
  direct?: boolean;
  phase: Phase;
  /* 0 to 1 while the engine and the models are coming. */
  load: number;
  captions: Caption[];
  grounded: boolean;
  onGrounded(on: boolean): void;
  onHush(): void;
  /* Take the assistant out of the call. */
  onRemove(): void;
  onClose(): void;
}

export function AgentPanel(p: AgentPanelProps) {
  const t = useT();
  const own = p.name === undefined || p.name === "LosOS";
  const log = React.useRef<HTMLOListElement>(null);
  React.useEffect(() => {
    log.current?.scrollTo({ top: log.current.scrollHeight });
  }, [p.captions.length]);

  return (
    <CallPanel
      title={own ? t("calls.agent") : (p.name ?? "")}
      status={
        <p className="text-[13px] text-muted" data-agent-status="">
          {t(p.direct === true && p.phase === "listening" ? "calls.agentPhase.listeningDirect" : `calls.agentPhase.${p.phase}`)}
        </p>
      }
      onClose={p.onClose}
      data-agent-panel=""
      data-phase={p.phase}
    >
      {p.phase === "loading" ? <Progress value={Math.round(p.load * 100)} label={t("calls.agentLoading")} /> : null}

      <ol ref={log} aria-live="polite" data-agent-captions="" className="flex max-h-56 flex-col gap-2 overflow-y-auto text-[14px]">
        {p.captions.length === 0 ? <li className="text-ink">{t("calls.agentHint")}</li> : null}
        {p.captions.map((c, i) => (
          <li key={i} data-agent-caption={c.agent ? "agent" : "person"} className={c.agent ? "text-ink" : "text-muted"}>
            <span className="font-medium">{c.who}:</span> {c.text}
          </li>
        ))}
      </ol>

      <label className="flex items-start justify-between gap-4">
        <span>
          <span className="block text-[14px] font-medium text-ink">{t("calls.agentGrounded")}</span>
          <span className="block text-[13px] text-muted">{t(p.direct === true ? "calls.agentGroundedDirect" : "calls.agentGroundedDetail")}</span>
        </span>
        <Switch aria-label={t("calls.agentGrounded")} isSelected={p.grounded} onChange={p.onGrounded} />
      </label>

      <Alert>
        <KeylineIcon icon={KeyRound} />
        <AlertDescription>{t(p.direct === true ? "calls.agentPrivacyDirect" : "calls.agentPrivacy", { name: p.name ?? "LosOS" })}</AlertDescription>
      </Alert>

      <div className="flex justify-between gap-2">
        <Button variant="ghost" disabled={p.phase !== "speaking" && p.phase !== "thinking"} onClick={p.onHush}>
          <KeylineIcon icon={VolumeOff} size={16} />
          {t("calls.agentHush")}
        </Button>
        <Button variant="ghost" onClick={p.onRemove}>
          {own ? t("calls.agentRemove") : t("calls.agentRemoveNamed", { name: p.name ?? "" })}
        </Button>
      </div>
    </CallPanel>
  );
}
