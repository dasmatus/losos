/* Whether a page's GraphQL variables fit the schema. async-graphql refuses
 * the whole request when one does not (its is_valid_input_value), and the
 * stubs behind graph-bridge.ts would answer it anyway. Playwright sends
 * `checkInPage` as text, so everything it uses is inside it. */

import type { Ref, SchemaFile } from '../scripts/graph/schema.ts';

/** What each root field's arguments and each input object's fields are. */
export interface Takes {
  fields: Record<string, Record<string, Ref>>;
  inputs: Record<string, Record<string, Ref>>;
}

interface Asked {
  name: string;
  /** Argument names, each with the variable it takes. */
  given: Record<string, string>;
}

declare global {
  interface Window {
    /** Why the server refuses these variables, or null. */
    graphMisfit(takes: Takes, asked: Asked[], variables: Record<string, unknown>): string | null;
  }
}

export function takesOf(files: SchemaFile[]): Takes {
  const refs = (members: { name: string; type: Ref }[]) => Object.fromEntries(members.map(({ name, type }) => [name, type]));
  const inputs = files.flatMap(({ types }) => types.filter(({ input }) => input));
  return {
    fields: Object.fromEntries(files.flatMap(({ roots }) => roots.map(({ name, given }) => [name, refs(given)]))),
    inputs: Object.fromEntries(inputs.map(({ name, members }) => [name, refs(members)])),
  };
}

export function checkInPage(): void {
  const scalars: Record<string, (value: unknown) => boolean> = {
    Int: Number.isInteger,
    Float: (value) => typeof value === 'number',
    String: (value) => typeof value === 'string',
    Boolean: (value) => typeof value === 'boolean',
    ID: (value) => typeof value === 'string' || Number.isInteger(value),
    JSON: () => true,
  };

  function spelled({ name, item, required }: Ref): string {
    return `${item === null ? name : `[${spelled(item)}]`}${required ? '!' : ''}`;
  }

  function wrongValue(inputs: Takes['inputs'], type: Ref, value: unknown, at: string): string | null {
    const expected = `"${at}", expected type "${spelled({ ...type, required: false })}"`;
    if (value === null) return type.required ? expected : null;
    const { item, name } = type;
    // One value where a list goes is a list of one.
    if (item !== null && !Array.isArray(value)) return wrongValue(inputs, item, value, at);
    if (item !== null) return first(value as unknown[], (one, index) => wrongValue(inputs, item, one, `${at}.${index}`));
    const members = inputs[name];
    if (members !== undefined) return wrongObject(inputs, name, members, value, at);
    const fits = scalars[name];
    if (fits === undefined) throw new Error(`the schema declares no input or scalar ${name}`);
    return fits(value) ? null : expected;
  }

  function wrongObject(inputs: Takes['inputs'], name: string, members: Record<string, Ref>, value: unknown, at: string): string | null {
    // The server leaves this one to the route, which reads no such body.
    if (typeof value !== 'object' || Array.isArray(value)) return `"${at}", expected type "${name}"`;
    const held = value as Record<string, unknown>;
    const wrong = first(Object.entries(members), ([key, type]) => {
      if (key in held) return wrongValue(inputs, type, held[key], `${at}.${key}`);
      return type.required ? `"${at}", field "${key}" of type "${spelled(type)}" is required but not provided` : null;
    });
    const unknown = Object.keys(held).find((key) => !(key in members));
    return wrong ?? (unknown === undefined ? null : `"${at}", unknown field "${unknown}" of type "${name}"`);
  }

  function first<T>(all: T[], wrong: (one: T, index: number) => string | null): string | null {
    for (const [index, one] of all.entries()) {
      const found = wrong(one, index);
      if (found !== null) return found;
    }
    return null;
  }

  window.graphMisfit = ({ fields, inputs }, asked, variables) =>
    first(asked, ({ name, given }) => {
      const args = fields[name] ?? {};
      const stranger = Object.keys(given).find((arg) => !(arg in args));
      if (stranger !== undefined) return `Unknown argument "${stranger}" on field "${name}"`;
      return first(Object.entries(args), ([arg, type]) => {
        const value = variables[given[arg] ?? ''];
        if (value === undefined) return type.required ? `Field "${name}" argument "${arg}" of type "${spelled(type)}" is required but not provided` : null;
        const wrong = wrongValue(inputs, type, value, arg);
        return wrong === null ? null : `Invalid value for argument ${wrong}`;
      });
    });
}
