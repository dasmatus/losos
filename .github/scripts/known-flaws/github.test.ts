import { expect, test } from "bun:test";
import { GitHub } from "./github.ts";

test("finds nixpkgs' pull requests and says which are merged", async () => {
  let asked = "";
  const github = new GitHub("a/b", "", async (url) => {
    asked = new URL(url).searchParams.get("q") ?? "";
    const pull = (number: number, merged_at: string | null) => ({ number, title: "glibc: fix", state: merged_at ? "closed" : "open", pull_request: { merged_at } });
    return Response.json({ items: [{ number: 3, title: "glibc: security issues", state: "open" }, { ...pull(4, null), title: "[Backport release-26.11] glibc: fix" }, pull(2, null), pull(1, "2026-12-09T00:00:00Z")] });
  }, 0);
  expect((await github.nixpkgs("CVE-2026-1000")).map(({ number, state }) => [number, state])).toEqual([[2, "open"], [1, "merged"]]);
  expect(asked).toBe("repo:NixOS/nixpkgs is:pr CVE-2026-1000");
});

test("says what GitHub refused", async () => {
  const github = new GitHub("a/b", "", async () => new Response("bad words", { status: 422 }), 0);
  expect(github.nixpkgs("x")).rejects.toThrow("422 bad words");
});

test("does not take a list of issues for no pull request", () => {
  const github = new GitHub("a/b", "", async () => Response.json({ items: [{ number: 3, title: "glibc: security issues", state: "open" }] }), 0);
  expect(github.nixpkgs("x")).rejects.toThrow("got issues");
});
