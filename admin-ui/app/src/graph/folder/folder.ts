/* Made by scripts/graph.ts from backend/graphql-office/folder.graphql: change that. */

import { folder, type AskOptions } from "../folder";
import type { OfficeFiles } from "./folder-types";
import type { OfficeDocument, OfficeFileInput, OfficeImport, OfficeTypes } from "./office-types-types";

/** The documents in the folder this box edits. */
export function officeFiles<T = OfficeFiles>(options: AskOptions = {}): Promise<T> {
  return folder.ask("officeFiles", "query officeFiles { officeFiles { files { id name folder size modified writable mode importTarget } } }", {}, options);
}

/** The file types LosOS Office opens, and how. */
export function officeTypes<T = OfficeTypes>(options: AskOptions = {}): Promise<T> {
  return folder.ask("officeTypes", "query officeTypes { officeTypes { extensions { extension mode edit importTarget } } }", {}, options);
}

/** Opens a document: how LosOS Office shows it, and whether the person may write. */
export function officeOpen<T = OfficeDocument>(given: { input: OfficeFileInput }, options: AskOptions = {}): Promise<T> {
  return folder.ask("officeOpen", "mutation officeOpen($input: OfficeFileInput!) { officeOpen(input: $input) { kind fileId name writable extension importTarget } }", given, options);
}

/** Reads a Word, Excel, PowerPoint or OpenDocument file as HTML, for the page to convert. */
export function officeImportPrepare<T = OfficeImport>(given: { input: OfficeFileInput }, options: AskOptions = {}): Promise<T> {
  return folder.ask("officeImportPrepare", "mutation officeImportPrepare($input: OfficeFileInput!) { officeImportPrepare(input: $input) { html name target } }", given, options);
}
