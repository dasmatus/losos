/* A GraphQL question sent as a GET, for a service this box may not have.
 * Where nothing serves the endpoint nginx answers a POST with a 405, which
 * the browser writes to its console, and a GET with the page itself. */

/** The address that asks `body` at `endpoint`, or null when it is a
 *  mutation, which only a POST may send. */
export function readingAddress(endpoint: string, body: string): string | null {
  const { query, variables } = JSON.parse(body) as { query: string; variables?: object };
  if (query.startsWith("mutation")) return null;
  return `${endpoint}?${new URLSearchParams({ query, variables: JSON.stringify(variables ?? {}) }).toString()}`;
}

/** Whether the service itself answered, and not the page. */
export function served(response: Response): boolean {
  return (response.headers.get("content-type") ?? "").includes("json");
}
