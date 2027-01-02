import { describe, expect, test } from "bun:test";
import { Issue } from "../opencode/issue-kinds.ts";
import { FlawReport } from "./flaw-report.ts";
import { GitHub, type OpenIssue } from "./github.ts";
import { IssuePlan } from "./issue-plan.ts";
import { Sample } from "./sample.ts";

const report = (value = "It crashes.") =>
  new FlawReport({ name: "libdemo", systems: new Map([["box", ["2.0"]]]), flaws: [Sample.flaw({ descriptions: [{ lang: "en", value }] })] }, [
    { number: 7, title: "libdemo: 2.0 -> 2.5", state: "merged" },
  ]);

const changes = async (issues: OpenIssue[], reports: Map<string, FlawReport>) => {
  const asked: string[] = [];
  const github = new GitHub("a/b", "", async (url, { method, body }) => {
    asked.push(`${method} ${new URL(url).pathname} ${Object.keys(JSON.parse(String(body))).join(",")}`);
    return Response.json({});
  });
  await new IssuePlan(issues).apply(reports, github);
  return asked;
};
const standing = (body: string): OpenIssue => ({ number: 4, title: report().title(), body });

describe("issues", () => {
  test("are opened, left alone, edited and closed", async () => {
    const reports = new Map([["libdemo", report()]]);
    expect(await changes([], reports)).toEqual(["POST /repos/a/b/issues title,body"]);
    expect(await changes([standing(report().body())], reports)).toEqual([]);
    expect(await changes([standing(report("Old words.").body())], reports)).toEqual(["PATCH /repos/a/b/issues/4 title,body"]);
    expect(await changes([standing(report().body())], new Map())).toEqual(["POST /repos/a/b/issues/4/comments body", "PATCH /repos/a/b/issues/4 state"]);
  });

  test("of anything else are never touched", async () => {
    expect(await changes([standing("A person wrote this about CVE-2026-1000.")], new Map())).toEqual([]);
  });

  test("give back the flaws they name", () => {
    expect(new IssuePlan([standing(report().body())]).flaws()).toEqual(["CVE-2026-1000"]);
  });

  test("carry no markup, mention or link from a stranger's text", () => {
    const body = report("Ask @someone <img src=x> [here](https://bad.example) | see #12").body();
    expect(body).not.toMatch(/@someone|<img|\[here\]|#12/);
  });
});

test("only the workflow's own issues count", async () => {
  const issue = { number: 1, title: "t", body: "b" };
  const answer = [{ ...issue, user: { login: "github-actions[bot]" } }, { ...issue, user: { login: "stranger" } }, { ...issue, user: { login: "github-actions[bot]" }, pull_request: {} }];
  expect(await new GitHub("a/b", "", async () => Response.json(answer)).issues()).toEqual([issue]);
});

test("OpenCode leaves these issues alone, also once labelled", () => {
  const raw = { number: 1, title: report().title(), body: report().body(), user: { login: "github-actions[bot]", type: "Bot" }, author_association: "NONE" };
  expect(new Issue({ ...raw, labels: [] }).kind()).toBeNull();
  expect(new Issue({ ...raw, labels: [{ name: "opencode" }] }).kind()).toBeNull();
});
