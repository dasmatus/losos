import { afterEach, expect, spyOn, test } from "bun:test";
import { History } from "../src/day-history";
import { fakeParse } from "./fake-parse";
import { FakeSql } from "./fake-sql";

const url = "https://history.example.com/";

function delivery(id: string | null): Request {
  return new Request(url, {
    method: "POST",
    headers: id === null ? {} : { "x-neon-trigger-invocation-id": id },
    body: JSON.stringify({
      version: 1,
      invocation_id: "one",
      trigger: { type: "schedule", id: "trigger-1", name: "daily-totals" },
      data: { scheduled_at: "2026-12-31T18:45:00Z" },
    }),
  });
}

function proxy(answer: Response) {
  return spyOn(globalThis, "fetch").mockResolvedValue(answer);
}

afterEach(() => spyOn(globalThis, "fetch").mockRestore());

test("a delivery from Neon keeps the totals under its own day", async () => {
  proxy(Response.json({ since: 5, narinfo_hit: 20, narinfo_miss: 8 }));
  const sql = new FakeSql([]);
  const answer = await new History(sql, fakeParse).answer(delivery("one"));
  expect(await answer.json()).toEqual({ day: "2026-12-31", since: 5, found: 20, missing: 8 });
  expect(sql.asked()[1]?.slice(2)).toEqual(["2026-12-31", "5", "20", "8"]);
});

test("a request without Neon's header, or with another one, writes nothing", async () => {
  const asked = proxy(Response.json({}));
  const sql = new FakeSql([]);
  for (const id of [null, "two"]) {
    expect((await new History(sql, fakeParse).answer(delivery(id))).status).toBe(401);
  }
  expect(sql.asked()).toEqual([]);
  expect(asked).not.toHaveBeenCalled();
});

test("a proxy that fails is a 503, so Neon tries again", async () => {
  spyOn(console, "error").mockImplementation(() => undefined);
  proxy(new Response("", { status: 502 }));
  const sql = new FakeSql([]);
  expect((await new History(sql, fakeParse).answer(delivery("one"))).status).toBe(503);
  expect(sql.asked()).toEqual([]);
});

test("the days are asked from the database once in ten minutes", async () => {
  const row = { day: "2026-12-30", taken_at: "2026-12-30T18:45:00Z", since: 0, found: 5, missing: 2 };
  const sql = new FakeSql([[row]]);
  const history = new History(sql, fakeParse);
  for (const _time of [1, 2]) {
    const answer = await history.answer(new Request(url));
    expect(await answer.json()).toMatchObject({ days: [{ day: "2026-12-30", ratio: 2.5 }] });
  }
  expect(sql.asked()).toHaveLength(1);
});
