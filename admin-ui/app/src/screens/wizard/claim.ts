/* Setting the box's first password: the public claim on a box nobody owns,
 * the gated route when this tab already holds the token, and a lost answer
 * asked for again. */

import { ApiError, claimBox, hasToken, isNotReady, isUnauthorized, saveToken, type ClaimResponse } from "@/lib/api";
import { t } from "@/lib/i18n";
import { isMissingRoute, postSetPassword } from "./api";

/* Claim the box when this tab holds no token, which on a fresh box is always;
 * change the password through the gated route when it does. The claim's reply
 * carries the admin token and it is stored before anything else happens, so a
 * failure after this point (the name missing from the reply, say) still leaves
 * the tab signed in rather than locked out of a box it just claimed. */
export async function setFirstPassword(
  password: string,
  name: string,
): Promise<{ user: string; login: string | null; adminKey: string | null }> {
  if (hasToken()) {
    const result = await postSetPassword(password);
    return { user: result.user, login: null, adminKey: null };
  }
  const claimed = await claimAgainIfTheReplyWasLost(password, name);
  saveToken(claimed.token);
  // `user` is the LosOS Cloud account; `name` is the LosOS Login name the
  // box made, which step 3 signs in with.
  return { user: claimed.user ?? name, login: claimed.name ?? name, adminKey: claimed.token };
}

/** A sign-in name lososd takes (backend/src/people.rs `validate_name`). */
export const signInName = /^[a-z][a-z0-9._-]{0,31}$/;

/* How many times the password step asks again when the claim's reply never arrived, and
 * how long it waits between asks. Six tries five seconds apart is about half
 * a minute of asking on top of whatever each request itself took. */
enum LostReply {
  Tries = 6,
  PauseMs = 5000,
}

/* A claim whose answer was lost on the way, as opposed to one lososd refused.
 *
 * On a box still warming up, setting the password once took longer than the
 * proxy in front of lososd waited, the browser got "HTTP 504", and lososd
 * finished anyway — password set, box claimed, and the admin key, which that
 * reply carries exactly once, delivered to nobody. The step showed an error
 * over a box that was in fact owned by the person reading it. lososd now
 * answers the same reply again to the same password for a few minutes after a
 * claim (backend/src/receipt.rs), so the right move on a lost reply is to ask
 * again, with the same password, rather than to report a failure the owner
 * cannot act on.
 *
 * 504 and 502 are the proxy speaking for a lososd that did not answer in
 * time or is restarting; 408 is the proxy giving up on the request; a fetch
 * that throws a TypeError never reached a server at all. A 4xx from lososd
 * itself (a short password, a box someone else claimed) is an answer, and is
 * not retried. */
function isLostReply(error: unknown): boolean {
  if (error instanceof ApiError) {
    return error.status === 408 || error.status === 502 || error.status === 504;
  }
  return error instanceof TypeError;
}

async function claimAgainIfTheReplyWasLost(
  password: string,
  name: string,
): Promise<ClaimResponse> {
  for (let attempt = 1; ; attempt += 1) {
    try {
      return await claimBox(password, name);
    } catch (error) {
      if (!isLostReply(error) || attempt >= LostReply.Tries) throw error;
      await new Promise((resolve) => setTimeout(resolve, LostReply.PauseMs));
    }
  }
}

/** The sentence for a refused password. */
export function describeSetPassword(error: unknown): string {
  if (isNotReady(error)) {
    return t("wizard.signin.err.notReady");
  }
  if (isUnauthorized(error)) {
    return t("wizard.signin.err.unauthorized");
  }
  if (isMissingRoute(error)) {
    return t("wizard.signin.err.missing");
  }
  if (error instanceof Error && error.message.length > 0) return error.message;
  return t("wizard.noAnswer");
}
