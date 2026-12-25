/* Turns a schema into TypeScript: for each file, its types and one function
 * per root field, which asks for everything the answer has. */

import type { Area } from "./areas";
import type { Declared, Member, Ref, RootField, SchemaFile } from "./schema";

/** A type that holds itself is asked for this many times down. */
enum Limit {
  Nested = 4,
}

const scalars: Readonly<Record<string, string>> = {
  String: "string",
  ID: "string",
  Boolean: "boolean",
  Int: "number",
  Float: "number",
  JSON: "unknown",
};

export class Writer {
  private readonly homes = new Map<string, string>();
  private readonly types = new Map<string, Declared>();

  constructor(
    private readonly area: Area,
    private readonly files: readonly SchemaFile[],
  ) {
    for (const file of files) {
      for (const type of file.types) {
        this.homes.set(type.name, file.name);
        this.types.set(type.name, type);
      }
    }
  }

  /** Every generated file's text, by its name in the area's folder. */
  all(): Map<string, string> {
    const written = new Map<string, string>();
    for (const file of this.files) {
      if (file.types.length > 0) written.set(`${file.name}-types.ts`, this.typesOf(file));
      if (file.roots.length > 0) written.set(`${file.name}.ts`, this.callsOf(file));
    }
    return written;
  }

  private header(file: SchemaFile): string {
    return `/* Made by scripts/graph.ts from ${this.area.schema}/${file.name}.graphql: change that. */`;
  }

  private typesOf(file: SchemaFile): string {
    const used = file.types.flatMap((type) => type.members.map((member) => member.type.name));
    const imports = this.imports(used, (home) => home !== file.name);
    return this.join([this.header(file), imports, ...file.types.map((type) => this.interfaceOf(type))]);
  }

  private callsOf(file: SchemaFile): string {
    const used = file.roots.flatMap((root) => [root.type.name, ...root.given.map((member) => member.type.name)]);
    const imports = [`import { ${this.client(file)}, type AskOptions } from "../${this.area.name}";`, this.imports(used, () => true)];
    return this.join([this.header(file), imports.filter(Boolean).join("\n"), ...file.roots.map((root) => this.callOf(root, this.taken(file) ? "client" : this.area.name))]);
  }

  /** The area's client. A field named like its area takes the name, so the
   *  file calls the client something else. */
  private client(file: SchemaFile): string {
    const { name } = this.area;
    return this.taken(file) ? `${name} as client` : name;
  }

  private taken(file: SchemaFile): boolean {
    return file.roots.some((root) => root.name === this.area.name);
  }

  private join(parts: string[]): string {
    return `${parts.filter((part) => part !== "").join("\n\n")}\n`;
  }

  private imports(names: string[], from: (home: string) => boolean): string {
    const wanted = new Map<string, Set<string>>();
    for (const name of names) {
      const home = this.homes.get(name);
      if (home === undefined && scalars[name] === undefined) throw new Error(`${this.area.schema} declares no type ${name}`);
      if (home !== undefined && from(home)) wanted.set(home, (wanted.get(home) ?? new Set()).add(name));
    }
    return [...wanted]
      .sort(([a], [b]) => a.localeCompare(b))
      .map(([home, types]) => `import type { ${[...types].sort().join(", ")} } from "./${home}-types";`)
      .join("\n");
  }

  private about(text: string | null, indent = ""): string {
    return text === null ? "" : `${indent}/** ${text.replaceAll("*/", "* /")} */\n`;
  }

  /** What may be left out is `?` in an input; in an answer it is null. */
  private member(member: Member, input: boolean, indent: string): string {
    const optional = input && !member.type.required ? "?" : "";
    return `${this.about(member.about, indent)}${indent}${member.name}${optional}: ${this.typeOf(member.type)};`;
  }

  private interfaceOf(type: Declared): string {
    const members = type.members.map((member) => this.member(member, type.input, "  "));
    return `export interface ${type.name} {\n${members.join("\n")}\n}`;
  }

  private typeOf(ref: Ref): string {
    const held = ref.item === null ? (scalars[ref.name] ?? ref.name) : this.listOf(ref.item);
    return ref.required || held === "unknown" ? held : `${held} | null`;
  }

  private listOf(item: Ref): string {
    const held = this.typeOf(item);
    return held.includes("|") ? `(${held})[]` : `${held}[]`;
  }

  private spelled(ref: Ref): string {
    return `${ref.item === null ? ref.name : `[${this.spelled(ref.item)}]`}${ref.required ? "!" : ""}`;
  }

  /** `{ a b { c } }` for everything `name` has, or nothing for a scalar. */
  private selection(name: string, inside: readonly string[]): string | null {
    const type = this.types.get(name);
    if (type === undefined) return "";
    if (inside.filter((outer) => outer === name).length >= Limit.Nested) return null;
    const picked = type.members.flatMap((member) => {
      const deeper = this.selection(member.type.name, [...inside, name]);
      return deeper === null ? [] : [`${member.name}${deeper}`];
    });
    return ` { ${picked.join(" ")} }`;
  }

  private document(root: RootField): string {
    const declared = root.given.map((member) => `$${member.name}: ${this.spelled(member.type)}`).join(", ");
    const passed = root.given.map((member) => `${member.name}: $${member.name}`).join(", ");
    const [taken, filled] = root.given.length === 0 ? ["", ""] : [`(${declared})`, `(${passed})`];
    return `${root.root} ${root.name}${taken} { ${root.name}${filled}${this.selection(root.type.name, []) ?? ""} }`;
  }

  private callOf(root: RootField, client: string): string {
    const held = this.typeOf(root.type);
    const members = root.given.map((member) => this.member({ ...member, about: null }, true, "").replace(/;$/, ""));
    const loose = root.given.every((member) => !member.type.required) ? " = {}" : "";
    const given = members.length === 0 ? "" : `given: { ${members.join("; ")} }${loose}, `;
    const passed = members.length === 0 ? "{}" : "given";
    return [
      `${this.about(root.about)}export function ${root.name}<T = ${held}>(${given}options: AskOptions = {}): Promise<T> {`,
      `  return ${client}.ask("${root.name}", "${this.document(root)}", ${passed}, options);`,
      "}",
    ].join("\n");
  }
}
