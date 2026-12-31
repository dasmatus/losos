import { expect, test } from "bun:test";

import { Bot, type Calls } from "./bot";
import { Setup } from "./setup";

class Told implements Calls {
  readonly #calls: { method: string; body: Record<string, unknown> }[] = [];
  get calls() {
    return this.#calls;
  }

  async call(method: string, body: Record<string, unknown> = {}): Promise<unknown> {
    this.#calls.push({ method, body });
    return method === "getMe" ? { username: "losos_box_bot" } : true;
  }
}

test("the bot's button opens the app, and it speaks three languages", async () => {
  const bot = new Told();
  expect(await new Setup(Setup.app).run(bot)).toBe("losos_box_bot");
  const button = bot.calls.find(({ method }) => method === "setChatMenuButton");
  expect(button?.body).toEqual({ menu_button: { type: "web_app", text: "Open", web_app: { url: "https://losos.dasmat.us/telegram/" } } });
  const spoken = bot.calls.filter(({ method }) => method === "setMyDescription").map(({ body }) => body.language_code);
  expect(spoken).toEqual(["", "sk", "de"]);
});

test("every text is as short as Telegram wants it", () => {
  for (const { short, long } of Object.values(Setup.words())) {
    expect(short.length).toBeLessThanOrEqual(120);
    expect(long.length).toBeLessThanOrEqual(512);
  }
});

test("an http page and a token that is none are refused", () => {
  expect(() => new Setup("http://losos.local/")).toThrow("https");
  expect(() => new Bot("hello")).toThrow("no bot token");
});
