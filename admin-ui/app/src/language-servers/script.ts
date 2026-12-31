/* TypeScript's language service, from the npm package `typescript`: what
 * typescript-language-server asks too, without the program in between. */

import type { Hint } from "./protocol";
import { run, serve } from "./serve";
import { ScriptFiles } from "./script-files";
import { ScriptProjects } from "./script-projects";
import type { TypeScript } from "./typescript";
import { texts, type Files } from "./untar";

/** What the package's script leaves behind. */
declare const ts: TypeScript;

function library(server: Files): Map<string, string> {
  const kept = [...server].filter(([path]) => /^package\/lib\/lib\..*d\.ts$/u.test(path));
  return texts(new Map(kept.map(([path, bytes]) => [path.slice("package/lib/".length), bytes])));
}

serve((server, code) => {
  run(server.get("package/lib/typescript.js"));
  const files = new ScriptFiles(code, library(server));
  const projects = new ScriptProjects(ts, files);
  return (path): Hint[] => {
    const name = files.nameOf(path);
    const text = files.read(name);
    if (text === undefined) return [];
    const found = projects.of(name).provideInlayHints(name, { start: 0, length: text.length }, { includeInlayParameterNameHints: "literals" });
    const starts = [0];
    for (let at = text.indexOf("\n"); at >= 0; at = text.indexOf("\n", at + 1)) starts.push(at + 1);
    const lineOf = (position: number) => starts.filter((start) => start <= position).length - 1;
    return found.map(({ position, text: words }) => {
      const line = lineOf(position);
      return [line + 1, position - (starts[line] ?? 0), words];
    });
  };
});
