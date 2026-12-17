import { expect, test } from "bun:test";
import { ScriptScanner } from "./scan.ts";

const script = new ScriptScanner();

test("a doc comment over five lines counts once", () => {
  expect(script.scan("/**\n * a\n * b\n * c\n * d\n */")).toEqual({ "long-doc-comment": 1 });
  expect(script.scan("/** one */\nconst lower = 1;")).toEqual({});
});

test("a SCREAMING_CASE top-level const counts in TypeScript", () => {
  expect(script.scan("export const LIMIT = 5;\nconst LIST: string[] = [];\n  const INNER = 1;")).toEqual({ constant: 2 });
});
