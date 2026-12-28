/* Reads a folder of `.graphql` files: the types in them, and the fields of
 * Query and Mutation with the route each one names. The box refuses any
 * other kind of definition (backend/graph), and so does this. */

import { Glob } from "bun";
import { type Word, wordsOf } from "./words";

export interface Ref {
  /** The named type at the bottom. */
  name: string;
  required: boolean;
  /** What a list holds; null when it is no list. */
  item: Ref | null;
}

export interface Member {
  name: string;
  about: string | null;
  type: Ref;
}

export interface RootField extends Member {
  root: "query" | "mutation";
  given: Member[];
  method: string;
  path: string;
}

export interface Declared {
  name: string;
  input: boolean;
  members: Member[];
}

/** One file: what it declares, in its own order. */
export interface SchemaFile {
  name: string;
  roots: RootField[];
  types: Declared[];
}

class Reader {
  private at = 0;

  constructor(private readonly words: Word[]) {}

  get done(): boolean {
    return this.at >= this.words.length;
  }

  private next(): Word {
    const word = this.words[this.at++];
    if (word === undefined) throw new Error("the file ends in the middle of a definition");
    return word;
  }

  private takes(is: string): boolean {
    const word = this.words[this.at];
    if (word === undefined || word.kind === "text" || word.is !== is) return false;
    this.at++;
    return true;
  }

  private expect(is: string): void {
    if (!this.takes(is)) throw new Error(`expected ${is}, found ${this.words[this.at]?.is ?? "the end"}`);
  }

  private name(): string {
    const word = this.next();
    if (word.kind !== "name") throw new Error(`expected a name, found ${word.is}`);
    return word.is;
  }

  private about(): string | null {
    return this.words[this.at]?.kind === "text" ? this.next().is : null;
  }

  private ref(): Ref {
    const item = this.takes("[") ? this.ref() : null;
    if (item !== null) this.expect("]");
    const name = item?.name ?? this.name();
    return { name, item, required: this.takes("!") };
  }

  private member(): Member {
    const about = this.about();
    const name = this.name();
    this.expect(":");
    return { name, about, type: this.ref() };
  }

  private root(root: "query" | "mutation"): RootField {
    const about = this.about();
    const name = this.name();
    const given: Member[] = [];
    if (this.takes("(")) while (!this.takes(")")) given.push(this.member());
    this.expect(":");
    const type = this.ref();
    for (const word of ["@", "route", "(", "is", ":"]) this.expect(word);
    const [method = "", path = ""] = this.next().is.split(" ");
    // The box runs a POST that only reads beside other reads; asking it is no different here.
    if (this.takes("reads")) for (const word of [":", "true"]) this.expect(word);
    this.expect(")");
    return { name, about, type, root, given, method, path };
  }

  definition(file: SchemaFile): void {
    this.about();
    this.takes("extend");
    const input = this.takes("input");
    if (!input) this.expect("type");
    const name = this.name();
    this.expect("{");
    const root = name === "Query" ? "query" : name === "Mutation" ? "mutation" : null;
    const members: Member[] = [];
    while (!this.takes("}")) {
      if (root === null) members.push(this.member());
      else file.roots.push(this.root(root));
    }
    if (root === null) file.types.push({ name, input, members });
  }
}

/** The file's definitions, out of its text. */
export function readFile(name: string, text: string): SchemaFile {
  const file: SchemaFile = { name, roots: [], types: [] };
  const reader = new Reader(wordsOf(text));
  while (!reader.done) reader.definition(file);
  return file;
}

/** Every `.graphql` file of `folder`, by name. A link is one that two
 *  services share, which the scan passes over unless told. */
export async function readSchema(folder: string): Promise<SchemaFile[]> {
  const found = await Array.fromAsync(new Glob("*.graphql").scan({ cwd: folder, onlyFiles: false }));
  return Promise.all(
    found.sort().map(async (path) => {
      const text = await Bun.file(`${folder}/${path}`).text();
      try {
        return readFile(path.replace(/\.graphql$/, ""), text);
      } catch (error) {
        throw new Error(`${folder}/${path}: ${String(error)}`);
      }
    }),
  );
}
