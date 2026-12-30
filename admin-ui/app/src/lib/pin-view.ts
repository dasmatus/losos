/* A pin (lib/pins.ts) as the sidebar and the palette draw it: its name, its
 * icon and where on this box it opens. */

import { CalendarCheck, CircleCheck, GitBranch, Package } from "@keyline-icons/react";
import type { Pin } from "./api";
import { CATALOGUE, CODE_BASE, FILES_BASE, type AppDefinition } from "./apps";
import { deployedHref, getDeployed, type Deployed, type DeployedList, type DeployState } from "./deployed";
import { fileTypeIcon, fileTypeKind, type FileTypeKind } from "./file-icons";
import type { MessageKey } from "./i18n";
import type { IconComponent } from "./icon";
import { pinKey } from "./pins";

export interface PinView {
  key: string;
  /** Translated by the caller when `labelKey` is set; otherwise shown as is
   *  (a file name, a repository name, a release name). */
  label: string;
  labelKey: MessageKey | null;
  /** A second line for the picker and the tooltip: the folder a file is
   *  in, the owner of a repository. */
  detail: string | null;
  icon: IconComponent;
  /** For a Cloud file: the kind of file, so the compact rail can tell a PDF
   *  from a note from a folder. */
  fileType?: FileTypeKind;
  href: string;
  /** A page of this app (a router link) rather than another app. */
  inApp: boolean;
  /** Opens in a new tab: an app or a service on its own port. */
  newTab: boolean;
  /** How an app or a service is doing, while it is not running. */
  state?: DeployState | "gone";
}

function tileDefinition(app: string): AppDefinition | undefined {
  return CATALOGUE.find((entry) => entry.id === app);
}

function tileHref(definition: AppDefinition): string {
  const base =
    definition.provider === "files" ? FILES_BASE : definition.provider === "code" ? CODE_BASE : "";
  if (base === "") return definition.path;
  return `${base}${definition.path.startsWith("/") ? "" : "/"}${definition.path}`;
}

function parentOf(path: string): string {
  const cut = path.replace(/\/+$/, "").lastIndexOf("/");
  return cut <= 0 ? "/" : path.slice(0, cut);
}

function baseName(path: string): string {
  const trimmed = path.replace(/\/+$/, "");
  return trimmed.slice(trimmed.lastIndexOf("/") + 1) || trimmed;
}

/** The pin of an app or a service. */
export function pinOf(row: Deployed): Pin {
  return row.kind === "app" ? { kind: "app", release: row.id } : { kind: "service", install: row.id };
}

/** An app or a service: its name and page are the box's to say. Not running,
 *  or gone, it leads to the Store, which says why. */
function deployedPin(key: string, unnamed: string, deployed: DeployedList): PinView {
  const row = deployed.rows?.find((entry) => entry.key === key);
  const href = deployedHref(row);
  const state = row?.state ?? (deployed.rows === null ? "unknown" : "gone");
  return {
    key,
    label: row?.name ?? unnamed,
    labelKey: row === undefined && unnamed === "" ? "store.kind.service" : null,
    detail: null,
    icon: Package,
    href: href ?? "/apps",
    inApp: href === null,
    newTab: href !== null,
    ...(state === "running" || state === "unknown" ? {} : { state }),
  };
}

/** Where a pin opens and how it is drawn, or null for a pin that names
 *  nothing this page knows (a tile id from a newer catalogue). `names` are
 *  the titles of issue and project pins, by {@link pinKey}. */
export function viewPin(
  pin: Pin,
  deployed: DeployedList = getDeployed(),
  names: ReadonlyMap<string, string> = new Map(),
): PinView | null {
  const key = pinKey(pin);
  switch (pin.kind) {
    case "tile": {
      const definition = tileDefinition(pin.app);
      if (definition === undefined) return null;
      return {
        key,
        label: definition.name,
        labelKey: definition.name,
        detail: null,
        icon: definition.icon,
        href: tileHref(definition),
        inApp: definition.provider === "box",
        newTab: false,
      };
    }
    case "app":
      return deployedPin(key, pin.release, deployed);
    case "service":
      return deployedPin(key, "", deployed);
    case "file":
      return {
        key,
        label: baseName(pin.path),
        labelKey: null,
        detail: parentOf(pin.path),
        icon: fileTypeIcon(baseName(pin.path), pin.folder),
        fileType: fileTypeKind(baseName(pin.path), pin.folder),
        // LosOS Cloud's link by id: it opens the file's folder with the file
        // marked, or the folder, wherever it has been moved to since.
        href: `${FILES_BASE}/files?fileid=${String(pin.id)}`,
        inApp: false,
        newTab: false,
      };
    case "repo":
      return {
        key,
        label: pin.name,
        labelKey: null,
        detail: pin.owner,
        icon: GitBranch,
        href: `${CODE_BASE}/${encodeURIComponent(pin.owner)}/${encodeURIComponent(pin.name)}`,
        inApp: false,
        newTab: false,
      };
    case "issue":
    case "project": {
      const name = names.get(key);
      return {
        key,
        label: name ?? pin.key,
        labelKey: null,
        detail: name === undefined ? null : pin.key,
        icon: pin.kind === "issue" ? CircleCheck : CalendarCheck,
        href: `${CODE_BASE}/issues/${pin.kind === "project" ? "p/" : ""}${encodeURIComponent(pin.key)}`,
        inApp: false,
        newTab: false,
      };
    }
  }
}
