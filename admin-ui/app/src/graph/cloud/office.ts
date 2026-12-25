/* Made by scripts/graph.ts from backend/graphql-cloud/office.graphql: change that. */

import { cloud, type AskOptions } from "../cloud";
import type { OfficeConverted } from "./office-types";
import type { OfficeDocument, OfficeFileInput, OfficeImport, OfficeTypes } from "./office-types-types";

/** The file types LosOS Office opens, and how. */
export function officeTypes<T = OfficeTypes>(options: AskOptions = {}): Promise<T> {
  return cloud.ask("officeTypes", "query officeTypes { officeTypes { extensions { extension mode edit importTarget } } }", {}, options);
}

/** The text of a template. */
export function officeTemplate<T = string>(given: { id: number }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("officeTemplate", "query officeTemplate($id: Int!) { officeTemplate(id: $id) }", given, options);
}

/** Opens a document: how LosOS Office shows it, and whether the person may write. */
export function officeOpen<T = OfficeDocument>(given: { input: OfficeFileInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("officeOpen", "mutation officeOpen($input: OfficeFileInput!) { officeOpen(input: $input) { kind fileId name writable extension importTarget } }", given, options);
}

/** Reads a Word, Excel, PowerPoint or OpenDocument file as HTML, for the page to convert. */
export function officeImportPrepare<T = OfficeImport>(given: { input: OfficeFileInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("officeImportPrepare", "mutation officeImportPrepare($input: OfficeFileInput!) { officeImportPrepare(input: $input) { html name target } }", given, options);
}

/** Copies a plain document into one file that can hold its pictures. */
export function officeConvert<T = OfficeConverted>(given: { input: OfficeFileInput }, options: AskOptions = {}): Promise<T> {
  return cloud.ask("officeConvert", "mutation officeConvert($input: OfficeFileInput!) { officeConvert(input: $input) { id name kind } }", given, options);
}
