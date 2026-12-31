import { expect, test } from "bun:test";
import { AiPrompts } from "./scan.ts";

test("a system message without the rule on wording is found, with its line", () => {
  const prompts = new AiPrompts();
  expect(prompts.scan('json!([\n  { "role": "system", "content": system },\n])')).toEqual([2]);
  expect(prompts.scan('{ "role": "system",\n  "content": "You are a bot." }')).toEqual([1]);
  expect(prompts.scan('[{ role: "system", content: prompt }]')).toEqual([1]);
});

test("a system message with the rule, and any other message, pass", () => {
  const prompts = new AiPrompts();
  expect(prompts.scan('{ "role": "system", "content": Writing::with(system) }')).toEqual([]);
  expect(prompts.scan('{ "role": "user", "content": question }')).toEqual([]);
});

test("tests may send any prompt", () => {
  expect(AiPrompts.reads("backend/ai-core/src/tag/mesh.rs")).toBe(true);
  expect(AiPrompts.reads("backend/ai-core/src/tag/mesh/tests.rs")).toBe(false);
  expect(AiPrompts.reads("admin-ui/app/tests/chat.browser.ts")).toBe(false);
});
