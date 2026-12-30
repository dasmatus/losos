import { t as translate } from "@/lib/i18n";
import { chatToken, dropChatToken, git, GitError, matrixSignIn, type User } from "./api";
import { failed } from "./failed";

/* Who is reading LosOS Repos, as the box answers it. The screen waits for
 * it with everything else it reads, and the sidebar draws it aside. */

export type Session =
  | { kind: "person"; me: User }
  /** Not signed in: someone reading what the box makes public. */
  | { kind: "visitor" }
  /** The box did not say. */
  | { kind: "unknown" };

/** What the answer is kept as. */
export enum SessionKey {
  Who = "git who",
}

export async function readSession(last?: Session): Promise<Session> {
  const vouched = vouchedHere();
  try {
    const me = vouched === null ? await git.me() : await matrixSignIn(vouched.token, vouched.server, vouched.name);
    return { kind: "person", me };
  } catch (error) {
    if (vouched !== null) failed(translate("git.chatSignIn.failed"), error);
    if (last?.kind === "person") return last;
    const refused = error instanceof GitError && error.status === 401;
    if (refused && chatToken() !== null) {
      // The token is over. What was asked with it is asked again without.
      dropChatToken();
      window.location.reload();
    }
    return refused || (vouched !== null && error instanceof GitError) ? { kind: "visitor" } : (last ?? { kind: "unknown" });
  }
}

/** Whether the person's own box has just vouched for them. Nothing else is
 *  asked until its word is traded for a token. */
export function vouching(): boolean {
  return new URLSearchParams(window.location.hash.slice(1)).has("chat-token");
}

/** What the person's own box sent back, once: the hash is cleared. */
function vouchedHere(): { token: string; server: string; name: string } | null {
  const hash = new URLSearchParams(window.location.hash.slice(1));
  const token = hash.get("chat-token");
  const server = hash.get("chat-server");
  if (token === null || server === null) return null;
  window.history.replaceState(null, "", `${window.location.pathname}${window.location.search}`);
  return { token, server, name: hash.get("chat-name") ?? "" };
}
