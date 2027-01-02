/* Made by scripts/graph.ts from backend/graphql/assistant.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Ai, AssistantAsk, AssistantAskInput, AssistantStatus } from "./assistant-types";

/** The box's AI master switch and each AI feature as it is now. */
export function aiFeatures<T = Ai>(options: AskOptions = {}): Promise<T> {
  return box.ask("aiFeatures", "query aiFeatures { aiFeatures { disable office assistant builder tag review issues lend callsAgent faces repair } }", {}, options);
}

/** Whether the box's writing assistant can answer, with which model, and where it may be used. */
export function assistantStatus<T = AssistantStatus>(options: AskOptions = {}): Promise<T> {
  return box.ask("assistantStatus", "query assistantStatus { assistantStatus { available ready model office assistant } }", {}, options);
}

/** One ask of the writing assistant and its answer so far. */
export function assistantAskRead<T = AssistantAsk>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("assistantAskRead", "query assistantAskRead($id: String!) { assistantAskRead(id: $id) { id state answer cut thinking repeated pages { title href } error } }", given, options);
}

/** Ask the box's writing assistant about some sources; poll assistantAskRead for the answer. */
export function assistantAsk<T = AssistantAsk>(given: { input: AssistantAskInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("assistantAsk", "mutation assistantAsk($input: AssistantAskInput!) { assistantAsk(input: $input) { id state answer cut thinking repeated pages { title href } error } }", given, options);
}

/** Stop one ask of the writing assistant. */
export function assistantAskStop<T = AssistantAsk>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("assistantAskStop", "mutation assistantAskStop($id: String!) { assistantAskStop(id: $id) { id state answer cut thinking repeated pages { title href } error } }", given, options);
}
