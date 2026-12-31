/* What the bot is told, in the three languages LosOS speaks. English also
 * goes in with no language, for everyone else. */

import type { Calls } from "./bot";

interface Words {
  /** Under the bot's name and in shared links: 120 characters at most. */
  short: string;
  /** In the empty chat, above Start: 512 at most. */
  long: string;
}

export class Setup {
  readonly #app: string;

  static get app(): string {
    return "https://losos.dasmat.us/telegram/";
  }

  constructor(app: string) {
    if (URL.parse(app)?.protocol !== "https:") throw new Error(`${app}: Telegram opens only an https address`);
    this.#app = app;
  }

  static words(): Record<string, Words> {
    return {
      "": {
        short: "Your LosOS box, inside Telegram.",
        long: "Press Open to reach your LosOS box: its files, repositories, chat and settings. You sign in on the box itself. This bot reads no messages and sends none.",
      },
      sk: {
        short: "Vaše zariadenie LosOS priamo v Telegrame.",
        long: "Stlačte Open a otvorte svoje zariadenie LosOS: súbory, repozitáre, chat aj nastavenia. Prihlásite sa priamo na zariadení. Tento bot žiadne správy nečíta ani neposiela.",
      },
      de: {
        short: "Deine LosOS-Box direkt in Telegram.",
        long: "Drücke Open, um deine LosOS-Box zu öffnen: Dateien, Repositorys, Chat und Einstellungen. Du meldest dich auf der Box selbst an. Dieser Bot liest und sendet keine Nachrichten.",
      },
    };
  }

  /** The bot's user name, once everything is set. */
  async run(bot: Calls): Promise<string> {
    const me = (await bot.call("getMe")) as { username: string };
    const button = { type: "web_app", text: "Open", web_app: { url: this.#app } };
    await bot.call("setChatMenuButton", { menu_button: button });
    for (const [language_code, { short, long }] of Object.entries(Setup.words())) {
      await bot.call("setMyShortDescription", { language_code, short_description: short });
      await bot.call("setMyDescription", { language_code, description: long });
    }
    return me.username;
  }
}
