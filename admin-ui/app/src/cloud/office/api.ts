/* Native LosOS Office: capabilities and open/import routing. A document is
 * in LosOS Cloud or in the box's Office folder, each with a GraphQL API of
 * its own that has the same fields. */

import { CloudError } from "@/cloud/error";
import * as inCloud from "@/graph/cloud/office";
import type { OfficeDocument, OfficeType } from "@/graph/cloud/office-types-types";
import * as inFolder from "@/graph/folder/folder";

export type { OfficeType } from "@/graph/cloud/office-types-types";

export interface OpenImport extends OfficeDocument {
  kind: "import";
}

export interface OpenAsIs extends OfficeDocument {
  kind: "native" | "view";
}

export type OpenResponse = OpenImport | OpenAsIs;

export type OfficeError = "notFound" | "unsupported" | "starting" | "signedOut" | "tooLarge" | "badFile" | "other";

export class OfficeFailure extends Error {
  readonly #reason: OfficeError;
  get reason() { return this.#reason; }
  readonly #extension: string;
  get extension() { return this.#extension; }
  constructor(
    reason: OfficeError,
    extension = "",
    /** What the box said, for the details a person can open. */
    readonly detail = "",
  ) {
    super(reason);
    this.#reason = reason;
    this.#extension = extension;
  }
}

export const CLOUD_OFFICE_API = "/cloud/api/office";

/** Where a document is: its GraphQL functions, and where a converted
 * document's bytes go. */
export interface OfficeHost {
  api: string;
  ask: Pick<typeof inFolder, "officeOpen" | "officeImportPrepare">;
}

export const cloudOffice: OfficeHost = { api: CLOUD_OFFICE_API, ask: inCloud };
export const folderOffice: OfficeHost = { api: "/office/api", ask: inFolder };

/** What a refusal with this HTTP status is called here. */
export function failureOf(status: number, text: string, extension = ""): OfficeFailure {
  if (status === 401) return new OfficeFailure("signedOut");
  if (status === 404) return new OfficeFailure("notFound");
  if (status === 422) return new OfficeFailure("unsupported", extension);
  if (status === 502 || status === 503) return new OfficeFailure("starting");
  if (status === 413) return new OfficeFailure("tooLarge", "", text);
  if (status === 400) return new OfficeFailure("badFile", "", text);
  return new OfficeFailure("other", "", text);
}

/** `asked`, with a refusal thrown as an OfficeFailure. */
export async function orFailure<T>(asked: Promise<T>): Promise<T> {
  try {
    return await asked;
  } catch (err) {
    if (!(err instanceof CloudError)) throw err;
    const { extension } = err.details;
    throw failureOf(err.status, err.message, typeof extension === "string" ? extension : "");
  }
}

export function openOffice(fileId: string, host = cloudOffice): Promise<OpenResponse> {
  return orFailure(host.ask.officeOpen<OpenResponse>({ input: { fileId } }, { quiet: true }));
}

export async function officeTypes(): Promise<OfficeType[]> {
  return (await orFailure(inCloud.officeTypes({ quiet: true }))).extensions ?? [];
}

export function opensInOffice(name: string, types: readonly OfficeType[]): boolean {
  const dot = name.lastIndexOf(".");
  if (dot <= 0) return false;
  const ext = name.slice(dot + 1).toLowerCase();
  return types.some((t) => t.extension === ext);
}

export function officeTypeFor(name: string, types: readonly OfficeType[]): OfficeType | null {
  const dot = name.lastIndexOf(".");
  if (dot <= 0) return null;
  const ext = name.slice(dot + 1).toLowerCase();
  return types.find((t) => t.extension === ext) ?? null;
}
