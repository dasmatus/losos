/* What the signed-in person lets their AI tools do on the box
 * (`/api/agents/grants`, backend/src/agents/grants.rs): reads always,
 * changes with `write`, administrator pages with `admin`, super duper
 * secure messages with `secure`. Only a person signed in with LosOS Login
 * has grants; the spare key gets a 403 and the section stays hidden. */

import { agentGrants, agentGrantsSet } from "@/graph/box/access";

export interface AgentGrants {
  write: boolean;
  admin: boolean;
  secure: boolean;
}

export type AgentGrant = keyof AgentGrants;

/** GET /api/agents/grants. */
export function getAgentGrants(): Promise<AgentGrants> {
  return agentGrants<AgentGrants>();
}

/** POST /api/agents/grants with the grants to change; answers all three. */
export function postAgentGrants(change: Partial<AgentGrants>): Promise<AgentGrants> {
  return agentGrantsSet<AgentGrants>({ input: change });
}
