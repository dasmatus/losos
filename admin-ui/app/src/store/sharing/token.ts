/* Reading what somebody pasted: a share link, a bare token, or the JSON the
 * box hands out. */

/** A token out of a share link: /share/<token>, /api/store/share/<token>,
 *  or ?token=<token>. Relative paths are read against a dummy origin so a
 *  signed link the box hands back still names its token. */
function tokenFromUrl(raw: string): string | null {
  try {
    const url = new URL(raw, "https://store.local");
    const segments = url.pathname.split("/").filter((segment) => segment !== "");
    const at = segments.lastIndexOf("share");
    const fromPath = at >= 0 ? segments[at + 1] : undefined;
    if (fromPath !== undefined) return decodeURIComponent(fromPath);
    return url.searchParams.get("token");
  } catch {
    return null;
  }
}

function usableToken(value: string | null): value is string {
  return value !== null && /^[A-Za-z0-9._~-]{1,200}$/.test(value);
}

/** A pasted share link, token or JSON, as the token it names. */
export function tokenFromInput(raw: string): { token: string } | { error: "empty" | "invalid" } {
  const text = raw.trim();
  if (text === "") return { error: "empty" };
  if (text.startsWith("{")) {
    try {
      const parsed = JSON.parse(text) as Record<string, unknown>;
      const candidate =
        typeof parsed["token"] === "string"
          ? parsed["token"]
          : typeof parsed["url"] === "string"
            ? tokenFromUrl(parsed["url"])
            : typeof parsed["link"] === "string"
              ? tokenFromUrl(parsed["link"])
              : null;
      return usableToken(candidate) ? { token: candidate } : { error: "invalid" };
    } catch {
      return { error: "invalid" };
    }
  }
  if (/^https?:\/\//i.test(text) || text.startsWith("/") || text.includes("/share/")) {
    const candidate = tokenFromUrl(text);
    return usableToken(candidate) ? { token: candidate } : { error: "invalid" };
  }
  return usableToken(text) ? { token: text } : { error: "invalid" };
}
