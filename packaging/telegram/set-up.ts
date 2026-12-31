/* Sets up a Telegram bot that opens the LosOS app: its button and
 * the texts a person reads before they press Start. The bot has no
 * program behind it, since Telegram opens the page by itself.
 *
 * Make a bot with @BotFather, then:
 *
 *   bun packaging/telegram/set-up.ts < token.txt
 *
 * The token comes on standard input, so it is in no command line, and it is
 * neither printed nor kept. LOSOS_TELEGRAM_APP names another page to open. */

import { Bot } from "./bot";
import { Setup } from "./setup";

const token = (await Bun.stdin.text()).trim();
const bot = new Bot(token);
const app = Bun.env.LOSOS_TELEGRAM_APP ?? Setup.app;
const name = await new Setup(app).run(bot);
console.log(`https://t.me/${name} opens ${app}`);
console.log(`https://t.me/${name}?startapp opens it too once @BotFather has that address as the bot's Main App.`);
