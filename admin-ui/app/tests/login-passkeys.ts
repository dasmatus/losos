/* LosOS Login's passkeys for the browser tests: the list, the password typed
 * again, and the register ceremony, kept the way losos-login keeps them. */

/** One request as either a Bun server or a Playwright route has it. */
export interface Asked {
  path: string;
  method: string;
  body: unknown;
}

export class LoginPasskeys {
  #ids: string[] = [];
  get ids() { return this.#ids; }
  set ids(value: string[]) { this.#ids = value; }
  /** Whether the password was typed again lately. */
  #elevated = true;
  set elevated(value: boolean) { this.#elevated = value; }

  /** The answer to a request under /auth/api/, or null for another path. */
  answer({ path, method, body }: Asked): { status: number; json: unknown } | null {
    const ok = (data: unknown = {}) => ({ status: 200, json: { status: "OK", data } });
    if (path === "/auth/api/user/factors") {
      const passkeys = this.#ids.map((id) => ({ id, label: "Laptop", created: 1, used: null }));
      return ok({ app: null, passkeys, appAvailable: true, elevatedUntil: null });
    }
    if (path === "/auth/api/user/session/elevation") {
      this.#elevated = true;
      return ok({ elevatedUntil: 9_999_999_999 });
    }
    if (path !== "/auth/api/secondfactor/webauthn/credential/register") return null;
    if (!this.#elevated) return { status: 403, json: { status: "KO", data: { reason: "elevation" } } };
    if (method === "GET") return ok({ publicKey: this.#options() });
    this.#ids.push((body as { response: { id: string } }).response.id);
    return ok();
  }

  /** What losos-login asks of a new passkey (sign-in-core's options.rs). */
  #options(): unknown {
    return {
      rp: { id: "localhost", name: "LosOS" },
      user: { id: "ZXZh", name: "eva", displayName: "Eva" },
      challenge: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
      pubKeyCredParams: [{ type: "public-key", alg: -7 }],
      excludeCredentials: [],
      authenticatorSelection: { residentKey: "preferred", requireResidentKey: false, userVerification: "preferred" },
      extensions: { prf: {} },
    };
  }
}
