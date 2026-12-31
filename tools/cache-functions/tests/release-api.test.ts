import { expect, spyOn, test } from "bun:test";
import { Releases } from "../src/release-api";
import { ReleaseTable } from "../src/release-table";
import { FakeSql } from "./fake-sql";

const listed = ["v0.9.0", "v0.10.0", "v0.9.1"].map((release) => ({ release, paths: 1 }));
const counted = { added: 1, removed: 1, unpacked: 9, ours: 0, ours_download: 0 };

function ask(sql: FakeSql, path: string, method = "GET"): Promise<Response> {
  const request = new Request(`https://releases.example.com${path}`, { method });
  return new Releases(new ReleaseTable(sql)).answer(request);
}

test("the newest version comes first", async () => {
  const { releases } = (await (await ask(new FakeSql([listed]), "/")).json()) as {
    releases: { release: string }[];
  };
  expect(releases.map(({ release }) => release)).toEqual(["v0.10.0", "v0.9.1", "v0.9.0"]);
});

test("a release is compared with the one before it, or the one asked for", async () => {
  for (const [path, since] of [["/v0.10.0", "v0.9.1"], ["/v0.10.0?since=v0.9.0", "v0.9.0"]] as const) {
    const answer = await ask(new FakeSql([listed, [counted], []]), path);
    expect(await answer.json()).toMatchObject({ release: "v0.10.0", changes: { since, added: 1 } });
  }
});

test("the oldest release has nothing to compare with", async () => {
  const answer = await ask(new FakeSql([listed]), "/v0.9.0");
  expect(await answer.json()).toMatchObject({ release: "v0.9.0", changes: null });
});

test("a name that is not on the list never reaches the database", async () => {
  for (const path of ["/v9", "/v0.9.1?since=v9"]) {
    const sql = new FakeSql([listed]);
    expect((await ask(sql, path)).status).toBe(404);
    expect(sql.asked()).toHaveLength(1);
  }
});

test("writing is refused, and a failure says nothing about the database", async () => {
  expect((await ask(new FakeSql([]), "/", "POST")).status).toBe(405);
  spyOn(console, "error").mockImplementation(() => undefined);
  const answer = await ask(new FakeSql([]), "/");
  expect(answer.status).toBe(503);
  expect(await answer.text()).not.toContain("database");
});
