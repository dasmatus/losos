/* How a page talks to the Telegram around it, without Telegram's own script:
 * a box loads nothing from another site, and its policy refuses it. The
 * messages are those of core.telegram.org/api/web-events. */

type Data = Record<string, unknown>;
type Heard = (data: Data) => void;

interface Around {
  TelegramWebviewProxy?: { postEvent: (event: string, data: string) => void };
  Telegram?: { WebView?: { receiveEvent?: (event: string, data?: Data) => void } };
  TelegramGameProxy?: { receiveEvent: (event: string, data?: Data) => void };
}

export enum Site {
  /** Where the browser version of Telegram runs, which frames a Mini App. */
  Web = "https://web.telegram.org",
}

export class Bridge {
  readonly #around = globalThis as unknown as Around;
  readonly #heard = new Map<string, Heard>();
  #listening = false;

  /** In a frame, a box cannot be shown: its pages refuse to be framed. */
  get framed(): boolean {
    return window.parent !== window;
  }

  /** Whether this page can say anything to Telegram. A Telegram that keeps
   *  its bridge to the Mini App's own site leaves a box's page without one. */
  get present(): boolean {
    return this.#around.TelegramWebviewProxy !== undefined || this.framed;
  }

  post(event: string, data: Data = {}): void {
    const proxy = this.#around.TelegramWebviewProxy;
    if (proxy !== undefined) proxy.postEvent(event, JSON.stringify(data));
    else if (this.framed) window.parent.postMessage(JSON.stringify({ eventType: event, eventData: data }), Site.Web);
  }

  on(event: string, heard: Heard): void {
    this.#heard.set(event, heard);
    if (this.#listening) return;
    this.#listening = true;
    const receiveEvent = (name: string, data?: Data) => this.#heard.get(name)?.(data ?? {});
    // Android calls the first, iOS and the desktop the second.
    this.#around.Telegram = { ...this.#around.Telegram, WebView: { receiveEvent } };
    this.#around.TelegramGameProxy = { receiveEvent };
    window.addEventListener("message", (message) => {
      if (message.source === window.parent && message.origin === Site.Web) Bridge.#unpack(message.data, receiveEvent);
    });
  }

  static #unpack(sent: unknown, receive: (name: string, data?: Data) => void): void {
    try {
      const { eventType, eventData } = JSON.parse(String(sent)) as { eventType?: unknown; eventData?: Data };
      if (typeof eventType === "string") receive(eventType, eventData);
    } catch {
      /* Not one of Telegram's. */
    }
  }
}
