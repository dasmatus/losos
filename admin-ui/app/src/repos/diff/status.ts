import type { MessageKey } from "@/lib/i18n";
import type { IconComponent } from "@/lib/icon";
import { FileMinus, FilePen, FilePlus } from "@keyline-icons/react";
import type { FileDiff } from "./file";

/** What happened to a file: its badge, and its mark in the tree. */
export interface StatusLook {
  tone: "ok" | "crit" | "warn" | "neutral";
  label: MessageKey;
  icon: IconComponent;
  colour: string;
}

export function statusLook(file: FileDiff): StatusLook {
  switch (file.status) {
    case "added":
      return { tone: "ok", label: "git.diff.status.added", icon: FilePlus, colour: "text-ok" };
    case "deleted":
      return { tone: "crit", label: "git.diff.status.deleted", icon: FileMinus, colour: "text-crit" };
    case "renamed":
      return { tone: "warn", label: "git.diff.status.renamed", icon: FilePen, colour: "text-warn" };
    case "copied":
      return { tone: "warn", label: "git.diff.status.copied", icon: FilePlus, colour: "text-warn" };
    case "changed":
      return { tone: "neutral", label: "git.diff.status.changed", icon: FilePen, colour: "text-ink" };
    default:
      return { tone: "neutral", label: "git.diff.status.modified", icon: FilePen, colour: "text-ink" };
  }
}
