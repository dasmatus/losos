/* Made by scripts/graph.ts from backend/graphql/t3code-env.graphql: change that. */

import { box, type AskOptions } from "../box";
import type { T3CodeExecInput, T3CodeExecResult, T3CodeFileReadInput, T3CodeFileReadResult, T3CodeFileWriteInput, T3CodeFileWriteResult, T3CodeFilesInput, T3CodeFilesResult } from "./t3code-env-types";

/** Read part of a file in the T3 Code environment this box's edge hosts. */
export function t3codeFileRead<T = T3CodeFileReadResult>(given: { input: T3CodeFileReadInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("t3codeFileRead", "query t3codeFileRead($input: T3CodeFileReadInput!) { t3codeFileRead(input: $input) { box content size offset truncated } }", given, options);
}

/** List a directory in the T3 Code environment this box's edge hosts. */
export function t3codeFiles<T = T3CodeFilesResult>(given: { input: T3CodeFilesInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("t3codeFiles", "query t3codeFiles($input: T3CodeFilesInput!) { t3codeFiles(input: $input) { box entries { name kind size } truncated } }", given, options);
}

/** Run a command in the T3 Code environment this box's edge hosts. */
export function t3codeExec<T = T3CodeExecResult>(given: { input: T3CodeExecInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("t3codeExec", "mutation t3codeExec($input: T3CodeExecInput!) { t3codeExec(input: $input) { box exitCode signal stdout stderr timedOut truncated } }", given, options);
}

/** Write a file in the T3 Code environment this box's edge hosts. */
export function t3codeFileWrite<T = T3CodeFileWriteResult>(given: { input: T3CodeFileWriteInput }, options: AskOptions = {}): Promise<T> {
  return box.ask("t3codeFileWrite", "mutation t3codeFileWrite($input: T3CodeFileWriteInput!) { t3codeFileWrite(input: $input) { box bytes } }", given, options);
}
