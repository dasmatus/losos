/* Made by scripts/graph.ts from backend/src/forge/graph/schema/workflow.graphql: change that. */

import { repos, type AskOptions } from "../repos";
import type { Cycle, CycleInput, LabelInput, Made, NewStateInput, StateEditInput } from "./workflow-types";

/** Adds a state. */
export function stateCreate<T = Made>(given: { key: string; input: NewStateInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("stateCreate", "mutation stateCreate($key: String!, $input: NewStateInput!) { stateCreate(key: $key, input: $input) { id } }", given, options);
}

/** Changes a state; its category stays what it was made with. */
export function stateEdit<T = boolean>(given: { id: number; input: StateEditInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("stateEdit", "mutation stateEdit($id: Int!, $input: StateEditInput!) { stateEdit(id: $id, input: $input) }", given, options);
}

/** Deletes a state; its issues move to the state `into`. */
export function stateDelete<T = boolean>(given: { id: number; into?: number | null }, options: AskOptions = {}): Promise<T> {
  return repos.ask("stateDelete", "mutation stateDelete($id: Int!, $into: Int) { stateDelete(id: $id, into: $into) }", given, options);
}

/** Adds a label. */
export function labelCreate<T = Made>(given: { key: string; input: LabelInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("labelCreate", "mutation labelCreate($key: String!, $input: LabelInput!) { labelCreate(key: $key, input: $input) { id } }", given, options);
}

/** Changes a label. */
export function labelEdit<T = boolean>(given: { id: number; input: LabelInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("labelEdit", "mutation labelEdit($id: Int!, $input: LabelInput!) { labelEdit(id: $id, input: $input) }", given, options);
}

/** Deletes a label. */
export function labelDelete<T = boolean>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("labelDelete", "mutation labelDelete($id: Int!) { labelDelete(id: $id) }", given, options);
}

/** Adds a cycle. */
export function cycleCreate<T = Cycle>(given: { key: string; input: CycleInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("cycleCreate", "mutation cycleCreate($key: String!, $input: CycleInput!) { cycleCreate(key: $key, input: $input) { id projectId number name starts ends } }", given, options);
}

/** Changes a cycle. */
export function cycleEdit<T = boolean>(given: { id: number; input: CycleInput }, options: AskOptions = {}): Promise<T> {
  return repos.ask("cycleEdit", "mutation cycleEdit($id: Int!, $input: CycleInput!) { cycleEdit(id: $id, input: $input) }", given, options);
}

/** Deletes a cycle; its issues stay. */
export function cycleDelete<T = boolean>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return repos.ask("cycleDelete", "mutation cycleDelete($id: Int!) { cycleDelete(id: $id) }", given, options);
}
