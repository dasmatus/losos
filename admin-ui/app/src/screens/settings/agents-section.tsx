import * as React from "react";

import { FieldError } from "@/components/ui/field";
import { useMe } from "@/lib/api";
import { getAgentGrants, postAgentGrants, type AgentGrant, type AgentGrants } from "@/lib/agent-grants";
import { partRead, usePartRead } from "./box-read";
import { useT } from "@/lib/i18n-react";
import { Group, GroupCaption, GroupTitle, PaneSection, SwitchRow } from "./rows";

/* Account › AI tools: what the person's AI tools may do through the LosOS
 * companion (`losos agents install`). Reads are always on; each switch
 * opens one more kind of call (lib/agent-grants.ts). */
/** Null where the box keeps none for this sign-in. */
export const grantsRead = partRead<AgentGrants | null>("agent grants", { ask: () => getAgentGrants(), refused: () => null });

export function AgentsSection({ disabled }: { disabled: boolean }) {
  const t = useT();
  const me = useMe();
  const { state: grants, put } = usePartRead(grantsRead);
  const [busy, setBusy] = React.useState(false);
  const [failed, setFailed] = React.useState(false);
  const ids = { write: React.useId(), admin: React.useId(), secure: React.useId() };

  if (grants === null) return null;

  const change = async (grant: AgentGrant, on: boolean) => {
    setBusy(true);
    setFailed(false);
    try {
      put(await postAgentGrants({ [grant]: on }));
    } catch {
      setFailed(true);
    } finally {
      setBusy(false);
    }
  };

  const words: Record<AgentGrant, [string, string]> = {
    write: [t("agents.grants.write"), t("agents.grants.writeHint")],
    admin: [t("agents.grants.admin"), t("agents.grants.adminHint")],
    secure: [t("agents.grants.secure"), t("agents.grants.secureHint")],
  };
  const shown: AgentGrant[] = me?.admin === true ? ["write", "admin", "secure"] : ["write", "secure"];
  return (
    <PaneSection data-testid="account-agents">
      <GroupTitle>{t("agents.grants.title")}</GroupTitle>
      <Group>
        {shown.map((grant, index) => (
          <SwitchRow
            key={grant}
            id={ids[grant]}
            option={`agents-${grant}`}
            title={words[grant][0]}
            description={words[grant][1]}
            checked={grants[grant]}
            disabled={disabled || busy}
            onCheckedChange={(on) => void change(grant, on)}
            last={index === shown.length - 1}
          />
        ))}
      </Group>
      <GroupCaption>{t("agents.grants.caption")}</GroupCaption>
      {failed ? <FieldError>{t("agents.grants.failed")}</FieldError> : null}
    </PaneSection>
  );
}
