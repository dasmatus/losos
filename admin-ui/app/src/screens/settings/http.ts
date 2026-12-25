/* What a pane does with an answer it cannot trust yet: a route this box does
 * not serve, or a value whose shape nobody has checked. */

import { ApiError } from "@/lib/api";

/** The box answered, and its answer was "I do not serve that route". */
export function notPresent(error: unknown): boolean {
  return error instanceof ApiError && (error.status === 404 || error.status === 501);
}

// ── Narrowing helpers for the boundary ────────────────────────────────────

/* Everything that comes back over the wire is `unknown` until one of these
 * has looked at it. A route that does not exist yet is a route whose eventual
 * response nobody has seen, so the parsers below accept a missing field and
 * refuse a wrong one rather than trusting a shape. */

export function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** A finite, non-negative byte count. Anything else — including a string of
 *  digits — is treated as "the box did not report this". */
export function byteCount(value: unknown): number | null {
  return typeof value === "number" && Number.isFinite(value) && value >= 0 ? value : null;
}

export function nonEmptyString(value: unknown): string | null {
  return typeof value === "string" && value.trim().length > 0 ? value.trim() : null;
}
