// The shapes a commit message must have; commit-msg and pre-push's `commits`
// check both read them from here.

/** A line that credits an AI session or tool; commit-msg refuses it and
 *  pre-push's `commits` check scans every commit message for it. */
export const attributionLine =
  /^(co-authored-by|generated[- ]with):|claude\.ai\/code\/session_/i;

/** A conventional commit subject: type, optional scope, optional breaking
 *  marker, colon, then a space and something. `Revert "…"` subjects are
 *  accepted separately. */
export const conventionalSubject = /^[a-z0-9][a-z0-9\/._-]*(\([^)]+\))?!?: \S/;
