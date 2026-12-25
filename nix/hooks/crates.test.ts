import { expect, test } from "bun:test";
import { hookCratesFor } from "./crates.ts";

test("the edge's schema is linted and tested with those who serve and ask it", () => {
  const found = hookCratesFor("edge/graph/graphql/box.graphql").sort();
  expect(found).toEqual(["backend", "edge/graph", "edge/registrar", "edge/vercel"]);
});

test("the GraphQL crate reaches the edge's schema too", () => {
  const found = hookCratesFor("backend/graph/src/lib.rs").sort();
  expect(found).toEqual(["admin-ui/tui", "backend", "backend/graph", "edge/graph", "edge/registrar", "edge/vercel"]);
});
