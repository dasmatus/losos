/* What the React Compiler leaves alone (compiler/): a component or a hook
 * that reads something React is not told about, found through every
 * function in between, and the parts of the UI built on objects that change
 * in place. Then the directives, in a bundle the compiler has gone over. */
import assert from "./assert.ts";
import { HiddenState } from "../compiler/hidden-state.ts";
import { KeepAsWritten } from "../compiler/keep-as-written.ts";

const src = `${import.meta.dir}/../src`;

const sources = new Map(Object.entries({
  "lib/store.ts": [
    "let seen = 0;",
    "export function count(): number {",
    "  return seen;",
    "}",
    "export function twice(n: number): number {",
    "  return n * 2;",
    "}",
    "export class Lock {",
    "  static held(room: string): boolean {",
    "    return localStorage.getItem(room) !== null;",
    "  }",
    "}",
    "function keep(first: number) {",
    "  let kept = first;",
    "  return {",
    "    get: () => kept,",
    "    set: (next: number) => { kept = next; },",
    "  };",
    "}",
    "const kept = keep(0);",
    "export default function latest(): number {",
    "  return kept.get();",
    "}",
    "export class Board {",
    "  #cards = 0;",
    "  add(): void {",
    "    this.#cards += 1;",
    "  }",
    "}",
  ].join("\n"),
  "lib/index.ts": 'export { count as total } from "./store";\nexport * from "./store";',
  "lib/words.ts": 'import { total } from "@/lib";\nexport const words = (name: string) => `${name} ${total()}`;',
  "view.tsx": [
    'import latest, { Lock, twice } from "@/lib/store";',
    'import { words } from "./lib/words";',
    "/* Plain() does not call words(\"x\"). */",
    "export function Plain({ n }: { n: number }) {",
    "  return <p>{twice(n)}</p>;",
    "}",
    "export function Far({",
    "  name,",
    "}: {",
    "  name: string;",
    "}) {",
    "  return <p>{words(name)}</p>;",
    "}",
    "export function useHeld(room: string): boolean {",
    "  return Lock.held(room);",
    "}",
    "export function ByReference({ names }: { names: string[] }) {",
    "  return <p>{names.map(words)}</p>;",
    "}",
    "export function Latest() {",
    "  return <p>{latest()}</p>;",
    "}",
    "export function Later() {",
    "  React.useEffect(() => {",
    "    latest();",
    "  }, []);",
    "  return <a onClick={() => latest()} ref={(at) => words(String(at))}>{twice(1)}</a>;",
    "}",
    "export function OwnWords({ words }: { words: string }) {",
    "  const twice = words;",
    "  return <p>{twice}</p>;",
    "}",
  ].join("\n"),
  "board.tsx": 'import type { Board } from "@/lib/store";\nexport function Cards({ board }: { board: Board }) {\n  return <p>{String(board)}</p>;\n}',
  "chat/row.tsx": "export function Row({ room }: { room: { name(): string } }) {\n  return <p>{room.name()}</p>;\n}",
}));

const hidden = new HiddenState(sources);
const readers = hidden.readers("view.tsx");
for (const name of ["Far", "useHeld", "ByReference", "Latest"]) assert.ok(readers.has(name), `${name} reads hidden state and was not found`);
assert.ok(!readers.has("Plain"), `Plain was left out: ${readers.get("Plain")}`);
for (const name of ["OwnWords", "Later"]) assert.ok(!readers.has(name), `${name} was left out: ${readers.get(name)}`);
assert.equal(hidden.liveFile("view.tsx"), null);
assert.ok(hidden.liveFile("board.tsx") !== null, "a component drawing an object that changes in place was compiled");
assert.ok(hidden.liveFile("chat/row.tsx") !== null, "LosOS Chat was compiled");

const marked = new KeepAsWritten(hidden).mark("view.tsx", sources.get("view.tsx")!);
assert.ok(marked.includes('}) { "use no memo";\n  return <p>{words(name)}'), "a signature over several lines lost its directive");
assert.ok(!marked.includes('n: number }) { "use no memo"'), "Plain carries the directive");

/* The places in the UI that showed old content once compiled. */
const real = await HiddenState.scan(src);
const left = (path: string, name: string) => assert.ok(real.liveFile(path) !== null || real.readers(path).has(name), `${path}: ${name} is compiled, and it reads hidden state`);
left("mail/encryption.tsx", "useUnlocked");
left("chat/security.tsx", "VerificationDialog");
left("cloud/notes/publish.tsx", "PublishDialog");
left("people/book-button.tsx", "BookButton");
left("components/pins-dialog.tsx", "FilesPicker");

/* What is left out for the language, or for who is signed in, must hear of a
 * new one by itself, since a compiled parent does not draw it again. The
 * ones named here have a hook that does. */
enum HeardOtherwise {
  Names = "TileBoundary StepBody HomeScreen StorageScreen",
}
const deaf: string[] = [];
for await (const path of new Bun.Glob("**/*.tsx").scan(src)) {
  if (real.liveFile(path) !== null) continue;
  const text = await Bun.file(`${src}/${path}`).text();
  for (const [name, why] of real.readers(path)) {
    const hook = /getLocale|intlTag/.test(why) ? "(?:T|Locale)" : why.endsWith("> me, which changes") ? "Me" : null;
    if (hook === null || HiddenState.isHook(name) || HeardOtherwise.Names.split(" ").includes(name)) continue;
    const from = text.search(new RegExp(`\\b(?:function|const|class) ${name}\\b`));
    if (!new RegExp(`\\buse${hook}\\(`).test(text.slice(from, text.indexOf("\n}\n", from)))) deaf.push(`${path}: ${name} (use${hook})`);
  }
}
assert.equal(deaf.length, 0, `these do not hear of what they draw: ${deaf.join(", ")}`);

/* A hook in a .ts file is never compiled, chat's send lock among them. */
const folder = `${Bun.env.TMPDIR ?? "/tmp"}/losos-react-compiler-${crypto.randomUUID()}`;
const hook = 'import * as React from "react";\nexport function useThing(a: { m(): number }) {\n  const [shown] = React.useState(0);\n  return { shown, x: a.m() };\n}\n';
const compiled = async (name: string, text: string) => {
  await Bun.write(`${folder}/${name}`, text);
  const built = await Bun.build({ entrypoints: [`${folder}/${name}`], target: "browser", reactCompiler: true, external: ["react", "react/*"] });
  return (await built.outputs[0]!.text()).includes("react/compiler-runtime");
};
try {
  assert.equal(await compiled("hook.ts", hook), false, "Bun compiles .ts now: mark those files too (compiler/keep-as-written.ts)");
  assert.equal(await compiled("hook.tsx", hook), true, "the React Compiler did not run");
  const placed = hook.replace("x: a.m()", "x: at.current").replace("  const [", "  const at = React.useRef(0);\n  const [");
  assert.equal(await compiled("ref.tsx", placed), false, "a ref read while drawing is compiled now: the scan has to look for it");
  assert.equal(await compiled("kept.tsx", hook.replace(") {\n", ') { "use no memo";\n')), false, "the directive in a function was ignored");
  assert.equal(await compiled("whole.tsx", `"use no memo";\n${hook}`), false, "the directive on a file was ignored");
} finally {
  await Bun.$`rm -rf ${folder}`;
}
console.log("ok: the React Compiler leaves hidden state alone");
