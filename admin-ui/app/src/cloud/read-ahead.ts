/* What each page of LosOS Cloud reads first, asked for while a pointer rests
 * on its link (lib/screens.ts). */
import { hrefParts } from "@/lib/site";
import { destination } from "./destination";
import { openVault, reloadVault, shownVault } from "./notes/vault-store";
import { noteText } from "./notes/questions";
import { office } from "./office/question";
import * as ask from "./questions";
import { begin } from "./reading";

function notes(path: string, search: string): void {
  const root = openVault(path, search);
  // Only listed: a vault that is not there yet is made by its page.
  if (shownVault(root) === null) void reloadVault(root).catch(() => {});
  begin(noteText(root, new URLSearchParams(search).get("note")));
}

function files(rest: string, params: URLSearchParams): void {
  const marked = params.get("fileid");
  if (marked === null) begin(ask.folder(rest));
  else begin(ask.file(Number(marked)));
}

function shared(rest: string, params: URLSearchParams): void {
  if (rest === "") return begin(ask.incoming);
  const inside = params.get("folder");
  begin(ask.sharedFolder(rest, inside === null ? undefined : Number(inside)));
}

type Reader = (rest: string, params: URLSearchParams) => void;

const readers: Readonly<Record<string, Reader>> = {
  "": () => begin(ask.folder("")),
  files,
  shared,
  recent: () => begin(ask.list("recent", "")),
  favorites: () => begin(ask.list("favorites", "")),
  search: (_, params) => begin(ask.list("search", params.get("q") ?? "")),
  photos: () => begin(ask.photos),
  trash: () => begin(ask.trash),
  devices: () => begin(ask.devices),
  edit: (rest, params) => begin(ask.document(Number(rest), params.get("share") ?? undefined)),
  // A new document from a template is made by its page alone.
  office: (rest) => (rest === "new" ? undefined : begin(office(rest))),
};

export function readAhead(address: string): void {
  const { path, search } = hrefParts(address);
  begin(destination(path, search));
  if (path === "/cloud/notes") return notes(path, search);
  const [, , place = "", ...rest] = path.split("/");
  const inside = decodeURIComponent(rest.join("/")).replace(/\/+$/, "");
  if (Object.hasOwn(readers, place)) readers[place]?.(inside, new URLSearchParams(search));
}
