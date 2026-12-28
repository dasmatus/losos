/* Why the box would not sign a person in to chat. */

import { ApiError } from "@/lib/api";

/** Why the page cannot open chat. */
export type Refusal = "signIn" | "off" | "starting" | "notForYou" | "broken";

export class ChatRefused extends Error {
  readonly #why: Refusal;
  get why() { return this.#why; }
  constructor(why: Refusal, message: string = why) {
    super(message);
    this.#why = why;
  }
}

/** What the box answers, with a refusal in chat's own words. Ask as the
 *  person signed in through LosOS Login: `{ anonymous: true }` leaves the
 *  spare key out. */
export async function orRefused<T>(asked: Promise<T>): Promise<T> {
  try {
    return await asked;
  } catch (error) {
    if (!(error instanceof ApiError)) throw error;
    if (error.status === 401) throw new ChatRefused("signIn");
    if (error.status === 404) throw new ChatRefused("off");
    if (error.status === 403) throw new ChatRefused("notForYou", error.message);
    if (error.status === 503) throw new ChatRefused("starting");
    throw new ChatRefused("broken", error.message);
  }
}
