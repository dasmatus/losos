/* The LosOS app up to 0.9.1 freezes Object.prototype on every page. Setting
 * `toString` or `constructor` on an object with none of its own then throws,
 * so a library doing it while it loads took its page with it: Chat did not
 * open. tests/app-locked.browser.ts loads every script of the pages that way. */
import type { PluginBuilder } from "bun";

enum Package {
  /** npm's, in place of the copy of Node's that Bun puts in a page. */
  Events = "events/events.js",
}

enum MediaPipe {
  From = "oi.prototype.toString=function(){return this.B.toString()}",
  To = 'Object.defineProperty(oi.prototype,"toString",{value:function(){return this.B.toString()}})',
}

enum Widgets {
  From = "exports.toString = toString;",
  To = 'Object.defineProperty(exports, "toString", { value: toString, enumerable: true });',
}

/** Libraries whose objects define the names they need, rather than set them. */
export class NamesOfItsOwn {
  static #swap(code: string, { From, To }: { From: string; To: string }, what: string): string {
    if (code.split(From).length !== 2) throw new Error(`${what} changed: look at names-of-its-own.ts again`);
    return code.replace(From, To);
  }

  /** MediaPipe's code, which bundler.ts patches for its usage logger too. */
  static mediaPipe(code: string): string {
    return NamesOfItsOwn.#swap(code, MediaPipe, "MediaPipe");
  }

  static into(build: PluginBuilder): void {
    build.onResolve({ filter: /^events$/ }, ({ resolveDir }) => ({ path: Bun.resolveSync(Package.Events, resolveDir) }));
    build.onLoad({ filter: /[\\/]matrix-widget-api[\\/]lib[\\/]templating[\\/]url-template\.js$/ }, async ({ path }) => ({
      contents: NamesOfItsOwn.#swap(await Bun.file(path).text(), Widgets, "matrix-widget-api"),
      loader: "js",
    }));
  }
}
