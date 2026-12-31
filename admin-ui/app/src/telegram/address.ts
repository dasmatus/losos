/* A box's address, as typed into the app, and the page to open there. */

/** The fragment a box's page learns from that Telegram is around it. */
export enum Mark {
  Telegram = "#telegram",
}

export class Address {
  readonly #url: URL;

  private constructor(url: URL) {
    this.#url = url;
  }

  /** Null for what is no web address, and for http: Telegram opens the app
   *  over https, from where a browser asks nothing over http. */
  static read(typed: string): Address | null {
    const text = typed.trim();
    const parsed = URL.parse(/^[a-z][a-z0-9+.-]*:\/\//i.test(text) ? text : `https://${text}`);
    if (parsed === null || parsed.protocol !== "https:" || parsed.username !== "" || parsed.password !== "") return null;
    return new Address(parsed);
  }

  /** What is saved and shown: no fragment, no slash at the end. */
  get url(): string {
    return `${this.#url.origin}${this.#url.pathname}`.replace(/\/+$/, "");
  }

  /** On the box's own network, where its admin pages answer. */
  get near(): boolean {
    const host = this.#url.hostname;
    return host.endsWith(".local") || /^(10|192\.168|172\.(1[6-9]|2\d|3[01]))\.[\d.]+$/.test(host);
  }

  /** From elsewhere a box answers with LosOS Cloud and LosOS Repos alone. */
  get page(): string {
    const path = this.#url.pathname;
    const open = path === "/" && !this.near ? "/cloud/" : path;
    return `${this.#url.origin}${open}${Mark.Telegram}`;
  }
}
