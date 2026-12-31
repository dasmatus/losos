/* A Telegram bot's own API (core.telegram.org/bots/api), one call at a time. */

export interface Calls {
  call(method: string, body?: Record<string, unknown>): Promise<unknown>;
}

export class Bot implements Calls {
  readonly #token: string;

  constructor(token: string) {
    if (!/^\d+:[A-Za-z0-9_-]{30,}$/.test(token)) throw new Error("standard input has no bot token, as @BotFather gives it");
    this.#token = token;
  }

  async call(method: string, body: Record<string, unknown> = {}): Promise<unknown> {
    let answer: { ok: boolean; result?: unknown; description?: string };
    try {
      const response = await fetch(`https://api.telegram.org/bot${this.#token}/${method}`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(body),
      });
      answer = (await response.json()) as typeof answer;
    } catch {
      // The error's own words can hold the address, and so the token.
      throw new Error(`${method}: Telegram did not answer`);
    }
    if (!answer.ok) throw new Error(`${method}: ${answer.description ?? "refused"}`);
    return answer.result;
  }
}
