/* A JSX element's props as the editor reads them (from-mdast.ts): plain
 * strings and flags only, checked against what its component takes, the
 * same props losos-mdx checks (backend/mdx/src/components.rs). */

import type { MdNode } from "./raw-number";

/** Each prop's text; null for a flag. */
export type Attrs = Record<string, string | null>;

/** The element's props, or null when one is an expression or a spread. */
export function propsOf(node: MdNode): Attrs | null {
  const out: Attrs = {};
  for (const a of node.attributes ?? []) {
    if (a.type !== "mdxJsxAttribute" || a.name === undefined) return null;
    if (a.value !== null && a.value !== undefined && typeof a.value !== "string") return null;
    out[a.name] = (a.value as string | null | undefined) ?? null;
  }
  return out;
}

/** Whether `props` holds only names from `allowed`, each with a value
 * (or none, for a flag) and the choices in range. */
export function fits(props: Attrs, allowed: Record<string, readonly string[] | "text" | "flag" | "number" | "date">, required: string[] = []): boolean {
  for (const [name, value] of Object.entries(props)) {
    const kind = allowed[name];
    if (kind === undefined) return false;
    if (kind === "flag") {
      if (value !== null) return false;
      continue;
    }
    if (value === null) return false;
    if (kind === "number" && !/^\d{1,4}$/.test(value)) return false;
    if (kind === "date" && !/^\d{4}-\d\d-\d\d$/.test(value)) return false;
    if (Array.isArray(kind) && !kind.includes(value)) return false;
  }
  return required.every((r) => props[r] !== undefined && props[r] !== null);
}
