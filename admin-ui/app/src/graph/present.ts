/* A GraphQL answer names every field, null where the route left one out.
 * A list a page sends back as it read it must not carry those nulls: lososd
 * refuses a key that the kind of pin or rule does not have. */

/** `value` without its null fields, however deep. */
export function present<T>(value: T): T {
  if (Array.isArray(value)) return value.map(present) as T;
  if (typeof value !== "object" || value === null) return value;
  const kept = Object.entries(value).filter(([, held]) => held !== null);
  return Object.fromEntries(kept.map(([name, held]) => [name, present(held)])) as T;
}
