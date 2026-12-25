/* Made by scripts/graph.ts from backend/graphql/problems.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { Problem, ProblemReport, ProblemSendInput, ProblemSending, Problems } from "./problems-types";

/** What the box noticed going wrong, newest first. */
export function problemsList<T = Problems>(options: AskOptions = {}): Promise<T> {
  return box.ask("problemsList", "query problemsList { problemsList { reporting { repository } problems { id kind unit process signal result title first last count dismissed documented { id page title { en sk de } } sent { url existing at } } } }", {}, options);
}

/** One problem with its details and log excerpt. */
export function problemRead<T = ProblemReport>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("problemRead", "query problemRead($id: String!) { problemRead(id: $id) { problem { id kind unit process signal result title first last count dismissed documented { id page title { en sk de } } sent { url existing at } } repository title digest body } }", given, options);
}

/** How far sending this problem's report is; problemRead has the text itself. */
export function problemSendPreview<T = ProblemSending>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("problemSendPreview", "query problemSendPreview($id: String!) { problemSendPreview(id: $id) { state repository uri code expires url existing message } }", given, options);
}

/** Send a problem report off the box to LosOS's developers. */
export function problemSend<T = ProblemSending>(given: { id: string; input?: ProblemSendInput | null }, options: AskOptions = {}): Promise<T> {
  return box.ask("problemSend", "mutation problemSend($id: String!, $input: ProblemSendInput) { problemSend(id: $id, input: $input) { state repository uri code expires url existing message } }", given, options);
}

/** Cancel sending a problem report. */
export function problemCancel<T = ProblemSending>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("problemCancel", "mutation problemCancel($id: String!) { problemCancel(id: $id) { state repository uri code expires url existing message } }", given, options);
}

/** Dismiss a problem. */
export function problemDismiss<T = Problem>(given: { id: string }, options: AskOptions = {}): Promise<T> {
  return box.ask("problemDismiss", "mutation problemDismiss($id: String!) { problemDismiss(id: $id) { id kind unit process signal result title first last count dismissed documented { id page title { en sk de } } sent { url existing at } } }", given, options);
}
