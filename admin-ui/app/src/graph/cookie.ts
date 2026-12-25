/* How LosOS Cloud's endpoints are asked: nginx signs the person in by the
 * browser's own session, so a request carries no token. */

import { CloudError } from "@/cloud/error";
import { Graph, type GraphAnswer } from "./client";

export interface AskOptions {
  signal?: AbortSignal | undefined;
  /** Leave the page alone when nobody is signed in: a page that only looks
   *  whether Cloud is there must not reload. */
  quiet?: boolean;
}

/** The error a body says it is, for an answer that is no GraphQL. */
function refusal(status: number, text: string, details: Record<string, unknown>): CloudError {
  const { code } = details;
  return new CloudError(status, typeof code === "string" ? code : "internal", text, details);
}

async function refused(response: Response): Promise<CloudError> {
  const body: unknown = await response.json().catch(() => null);
  const { error, ...details } = (typeof body === "object" ? (body ?? {}) : {}) as Record<string, unknown>;
  return refusal(response.status, typeof error === "string" ? error : response.statusText, details);
}

/** A quiet question goes as a GET, like the page itself: where nothing
 *  serves `endpoint` nginx answers a POST with a 405, which the browser
 *  writes to the console on every page. */
function askedAs(endpoint: string, body: string, { quiet = false }: AskOptions): [string, RequestInit] {
  const { query, variables } = JSON.parse(body) as { query: string; variables: object };
  if (!quiet || query.startsWith("mutation")) return [endpoint, { method: "POST", headers: { "Content-Type": "application/json" }, body }];
  const asked = new URLSearchParams({ query, variables: JSON.stringify(variables) });
  return [`${endpoint}?${asked.toString()}`, {}];
}

/** The client of `endpoint`; `signIn` takes the page to LosOS Login. */
export function byCookie(endpoint: string, signIn: () => void): Graph<AskOptions> {
  const signedOut = ({ quiet = false }: AskOptions): CloudError => {
    if (!quiet) signIn();
    return new CloudError(401, "signIn", "signed out");
  };
  return new Graph<AskOptions>({
    async send(body, options) {
      const [address, init] = askedAs(endpoint, body, options);
      const response = await fetch(address, { ...init, credentials: "same-origin", cache: "no-store", signal: options.signal ?? null });
      if (response.status === 401) throw signedOut(options);
      if (!response.ok) throw await refused(response);
      // The page itself, where nothing serves this endpoint.
      if (!(response.headers.get("content-type") ?? "").includes("json")) throw refusal(404, "no such service", { code: "notFound" });
      return (await response.json()) as GraphAnswer;
    },
    refusal: (status, message, details, options) => (status === 401 ? signedOut(options) : refusal(status, message, details)),
  });
}
