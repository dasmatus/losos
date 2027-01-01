import { expect, test } from "bun:test";
import { ReleaseNames } from "./release-name.ts";

const few = new ReleaseNames(["quiet", "brave"], ["river", "lamp"]);

test("a name is an adjective and a noun, with one capital", () => {
  expect(few.all()).toEqual(["Quiet river", "Quiet lamp", "Brave river", "Brave lamp"]);
  expect(few.draw([], (limit) => limit - 1)).toBe("Brave lamp");
});

test("a name an earlier release has is not drawn again", () => {
  const taken = ["quiet river", "Quiet lamp ", "", "New year, new beginnings"];
  expect(few.draw(taken, () => 0)).toBe("Brave river");
  expect(() => few.draw(few.all())).toThrow("every release name is taken");
});

test("the listed words are plain, and none is listed twice", async () => {
  const names = (await ReleaseNames.listed()).all();
  expect(names.length).toBeGreaterThan(10_000);
  expect(new Set(names).size).toBe(names.length);
  expect(names.filter((name) => !/^[A-Z][a-z]+ [a-z]+$/.test(name))).toEqual([]);
});
