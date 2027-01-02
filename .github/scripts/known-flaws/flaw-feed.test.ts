import { expect, test } from "bun:test";
import { FlawFeed } from "./flaw-feed.ts";

const page = (id: string) => ({ totalResults: 2001, vulnerabilities: [{ cve: { id, published: "2026-12-15T00:00:00.000", descriptions: [] } }] });

test("reads every page and asks again after a refusal", async () => {
  const asked: string[] = [];
  const feed = new FlawFeed(async (url) => {
    asked.push(new URL(url).searchParams.get("startIndex") ?? "");
    return asked.length === 1 ? new Response("", { status: 503 }) : Response.json(page(`CVE-2026-${asked.length}000`));
  }, 0);
  expect((await feed.recent(new Date("2027-01-02T00:00:00Z"))).map((flaw) => flaw.id())).toEqual(["CVE-2026-2000", "CVE-2026-3000"]);
  expect(asked).toEqual(["0", "0", "2000"]);
});

test("fails when the NVD stays silent, so that no issue is closed", async () => {
  expect(new FlawFeed(async () => new Response("", { status: 503 }), 0).recent(new Date())).rejects.toThrow("did not answer");
});
