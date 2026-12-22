import { intlTag, type MessageKey } from "@/lib/i18n";
import type { StoreShare, StoreShareMode } from "../types";

/* What the Sharing page says about one share. */

export function modeKey(mode: StoreShareMode): MessageKey {
  return mode === "repos" ? "storeSharing.mode.repos" : "storeSharing.mode.link";
}

/** The address a share hands out: the signed link, or the repository. */
export function shareValue(share: StoreShare): string {
  // The box names its link from its own root; whoever it goes to needs it whole.
  if (share.mode === "link") return new URL(share.url ?? `/share/${share.token}`, window.location.origin).href;
  return share.repoUrl ?? "";
}

/** The repository's own name: the last path (or git@host:) segment. */
export function repoName(url: string): string {
  const clean = url.trim().replace(/\/+$/, "").replace(/\.git$/i, "");
  const cut = Math.max(clean.lastIndexOf("/"), clean.lastIndexOf(":"));
  return cut >= 0 ? clean.slice(cut + 1) : clean;
}

export function formatWhen(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return date.toLocaleDateString(intlTag(), { day: "numeric", month: "short", year: "numeric" });
}

export function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** A share as the box answers it (or does not). */
export function isStoreShare(value: unknown): value is StoreShare {
  if (typeof value !== "object" || value === null) return false;
  const share = value as Partial<StoreShare>;
  return (
    typeof share.token === "string" &&
    typeof share.createdAt === "string" &&
    typeof share.item === "object" &&
    share.item !== null &&
    typeof share.item.name === "string"
  );
}
