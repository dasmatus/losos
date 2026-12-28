/* Made by scripts/graph.ts from backend/graphql/builder.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Build, BuildTriedInput, Builder, BuilderBuildStartInput, PostBuilderTried } from "./builder-types";

/** Whether Build with AI's model is there to ask, and the recent builds. */
export function builderStatus<T = Builder>(options: AskOptions = {}): Promise<T> {
  return box.ask("builderStatus", "query builderStatus { builderStatus { available reason model builds { id kind status prompt revision created_at finished_at lines fixing steps fault has_source } } }", {}, options);
}

/** One Build with AI build and how far it got. */
export function builderBuildRead<T = Build>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("builderBuildRead", "query builderBuildRead($id: String!) { builderBuildRead(id: $id) { steps { kind running problems shown skipped started_at } trial { id code } at_limit files { name content } name code problems notes prompt id kind status revision created_at finished_at lines fixing fault } }", given, options);
}

/** Start a Build with AI build of a widget or an app from a description. */
export function builderBuildStart<T = Build>(given: { input: BuilderBuildStartInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("builderBuildStart", "mutation builderBuildStart($input: BuilderBuildStartInput!) { builderBuildStart(input: $input) { steps { kind running problems shown skipped started_at } trial { id code } at_limit files { name content } name code problems notes prompt id kind status revision created_at finished_at lines fixing fault } }", given, options);
}

/** Stop a running Build with AI build. */
export function builderBuildStop<T = Build>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("builderBuildStop", "mutation builderBuildStop($id: String!) { builderBuildStop(id: $id) { steps { kind running problems shown skipped started_at } trial { id code } at_limit files { name content } name code problems notes prompt id kind status revision created_at finished_at lines fixing fault } }", given, options);
}

/** Reports what the page saw when it tried a built app. */
export function builderBuildTried<T = PostBuilderTried>(given: { id: string; input: BuildTriedInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("builderBuildTried", "mutation builderBuildTried($id: String!, $input: BuildTriedInput!) { builderBuildTried(id: $id, input: $input) { taken } }", given, options);
}
