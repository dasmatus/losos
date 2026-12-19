/* What the signed-in person lets their AI tools do on the box
 * (`/api/agents/grants`, backend/src/agents/grants.rs): reads always,
 * changes with `write`, administrator pages with `admin`, super duper
 * secure messages with `secure`. Only a person signed in with LosOS Login
 * has grants; the spare key gets a 403 and the section stays hidden. */

import * as React from "react";
import { call } from "./api";

export interface AgentGrants {
  write: boolean;
  admin: boolean;
  secure: boolean;
}

export type AgentGrant = keyof AgentGrants;

/** GET /api/agents/grants. */
export function getAgentGrants(): Promise<AgentGrants> {
  return call<AgentGrants>("/api/agents/grants");
}

/** POST /api/agents/grants with the grants to change; answers all three. */
export function postAgentGrants(change: Partial<AgentGrants>): Promise<AgentGrants> {
  return call<AgentGrants>("/api/agents/grants", {
    method: "POST",
    body: JSON.stringify(change),
    contentType: "application/json",
  });
}

/** The grants, null while loading or where the box keeps none for this
 *  sign-in, and a setter that saves one change and takes the answer. */
export function useAgentGrants(): {
  grants: AgentGrants | null;
  save: (change: Partial<AgentGrants>) => Promise<void>;
} {
  const [grants, setGrants] = React.useState<AgentGrants | null>(null);
  React.useEffect(() => {
    let live = true;
    getAgentGrants()
      .then((answer) => live && setGrants(answer))
      .catch(() => live && setGrants(null));
    return () => {
      live = false;
    };
  }, []);
  const save = React.useCallback(async (change: Partial<AgentGrants>) => {
    setGrants(await postAgentGrants(change));
  }, []);
  return { grants, save };
}
