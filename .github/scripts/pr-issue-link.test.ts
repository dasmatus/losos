import { expect, test } from "bun:test";

import { readFileSync } from "node:fs";
import { join } from "node:path";

import {
  addClosingReference,
  findPrBodyMarker,
  hasClosingReference,
  hasIssueBodyMarker,
  headQueryFromWorkflowRun,
  isPullRequestWorkflowRun,
  issueBodyMarker,
  prBodyMarker,
  prNumbersFromPullsList,
  prNumbersFromWorkflowRun,
  pullRequestSkipReason,
  renderIssueBody,
  stripCodeSegments,
} from "./pr-issue-link";

const repo = "dasmatus/losos";

const keywords = ["close", "closes", "closed", "fix", "fixes", "fixed", "resolve", "resolves", "resolved"] as const;

test("every closing keyword matches, in any case, with an optional colon", () => {
  for (const keyword of keywords) {
    expect(hasClosingReference(`${keyword} #1`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword.toUpperCase()} #1`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword} #12`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword}: #12`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword}:#12`, repo)).toBe(true);
    expect(hasClosingReference(`${keyword} #12 `, repo)).toBe(true);
  }
});

test("references in the same repository count in all three forms", () => {
  expect(hasClosingReference("Closes #7", repo)).toBe(true);
  expect(hasClosingReference("Closes dasmatus/losos#7", repo)).toBe(true);
  expect(hasClosingReference("Closes dasmatus/losos#7", repo)).toBe(true);
  expect(hasClosingReference("Fixes Dasmatus/Losos#7", repo)).toBe(true);
  expect(hasClosingReference("Fixes dasmatus/losos#7", repo)).toBe(true);
  expect(hasClosingReference("Resolved https://github.com/dasmatus/losos/issues/7", repo)).toBe(true);
  expect(hasClosingReference("Resolved https://github.com/Dasmatus/Losos/issues/7", repo)).toBe(true);
  expect(hasClosingReference("Closes: https://github.com/dasmatus/losos/issues/7", repo)).toBe(true);
});

test("a bare Closes # with no number does not count", () => {
  expect(hasClosingReference("Closes #", repo)).toBe(false);
  expect(hasClosingReference("Closes # ", repo)).toBe(false);
  expect(hasClosingReference("Closes #   ", repo)).toBe(false);
  expect(hasClosingReference("Closes #x", repo)).toBe(false);
  expect(hasClosingReference("Closes #0", repo)).toBe(false);
  expect(hasClosingReference("Closes #1x", repo)).toBe(false);
  expect(hasClosingReference("Closes #-1", repo)).toBe(false);
  expect(hasClosingReference("Closes #1.2", repo)).toBe(false);
  expect(hasClosingReference("Closes #1.", repo)).toBe(true);
});

test("a plain mention without a keyword does not count", () => {
  expect(hasClosingReference("#1", repo)).toBe(false);
  expect(hasClosingReference("see #1 for background", repo)).toBe(false);
  expect(hasClosingReference("dasmatus/losos#1", repo)).toBe(false);
  expect(hasClosingReference("https://github.com/dasmatus/losos/issues/1", repo)).toBe(false);
  expect(hasClosingReference("the issue was closed by #1", repo)).toBe(false);
});

test("keywords inside a word do not count", () => {
  expect(hasClosingReference("Unclosed #1", repo)).toBe(false);
  expect(hasClosingReference("SomethingCloses #1", repo)).toBe(false);
  expect(hasClosingReference("Closesx #1", repo)).toBe(false);
  expect(hasClosingReference("prefixfixes #1", repo)).toBe(false);
  expect(hasClosingReference("resolvedness #1", repo)).toBe(false);
});

test("references to other repositories do not count", () => {
  expect(hasClosingReference("Closes other/repo#1", repo)).toBe(false);
  expect(hasClosingReference("Closes dasmatus/losos-extra#1", repo)).toBe(false);
  expect(hasClosingReference("Closes dasmatus#1", repo)).toBe(false);
  expect(hasClosingReference("Closes https://github.com/other/repo/issues/1", repo)).toBe(false);
  expect(hasClosingReference("Closes https://github.com/dasmatus/losos-extra/issues/1", repo)).toBe(false);
  expect(hasClosingReference("Closes https://example.com/dasmatus/losos/issues/1", repo)).toBe(false);
  expect(hasClosingReference("Closes http://github.com/dasmatus/losos/issues/1", repo)).toBe(false);
});

test("references inside fenced code blocks do not count", () => {
  expect(hasClosingReference("```\nCloses #1\n```", repo)).toBe(false);
  expect(hasClosingReference("```md\nCloses #1\n```", repo)).toBe(false);
  expect(hasClosingReference("~~~\nCloses #1\n~~~", repo)).toBe(false);
  expect(hasClosingReference("```\nCloses #1\n```\n\nCloses #2", repo)).toBe(true);
  expect(hasClosingReference("```\nCloses #1\n```\n\nCloses #1", repo)).toBe(true);
  expect(hasClosingReference("```\nnot code\n```\n\nCloses #1", repo)).toBe(true);
  expect(hasClosingReference("```\nCloses #1", repo)).toBe(false);
  expect(hasClosingReference("```\n```\n```\nCloses #1\n```", repo)).toBe(false);
});

test("references inside inline code do not count", () => {
  expect(hasClosingReference("`Closes #1`", repo)).toBe(false);
  expect(hasClosingReference("``Closes #1``", repo)).toBe(false);
  expect(hasClosingReference("`Closes #1` and `fix #2`", repo)).toBe(false);
  expect(hasClosingReference("`Closes #1`\n\nCloses #2", repo)).toBe(true);
  expect(hasClosingReference("Closes `#1`", repo)).toBe(false);
  expect(hasClosingReference("Closes `x` #1", repo)).toBe(false);
  expect(hasClosingReference("Closes `x`#1", repo)).toBe(false);
});

test("code stripping keeps surrounding text and inserts no false joins", () => {
  expect(stripCodeSegments("a `x` b")).toBe("a \x00 b");
  expect(stripCodeSegments("```\nx\n```")).toBe("\x00\n\n");
  expect(stripCodeSegments("Closes `x`#1")).not.toMatch(/Closes\s+#1/);
});

test("marker for an issue created for this pull request", () => {
  expect(issueBodyMarker(12)).toBe("<!-- losos-pr-issue-link: pr #12 -->");
  expect(hasIssueBodyMarker("hello\n<!-- losos-pr-issue-link: pr #12 -->\nworld", 12)).toBe(true);
  expect(hasIssueBodyMarker("<!-- losos-pr-issue-link: pr #12 -->", 123)).toBe(false);
  expect(hasIssueBodyMarker("<!-- losos-pr-issue-link: pr #12x -->", 12)).toBe(false);
  expect(hasIssueBodyMarker("<!-- losos-pr-issue-link: pr #12 -->", 1)).toBe(false);
  expect(hasIssueBodyMarker("", 12)).toBe(false);
});

test("marker in the pull request body names the issue number", () => {
  expect(prBodyMarker(34)).toBe("<!-- losos-pr-issue-link: issue #34 -->");
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #34 -->")).toBe(34);
  expect(findPrBodyMarker("x\n<!-- losos-pr-issue-link: issue #34 -->\ny")).toBe(34);
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #34 -->\n<!-- losos-pr-issue-link: issue #35 -->")).toBe(34);
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: pr #34 -->")).toBeNull();
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #x -->")).toBeNull();
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #0 -->")).toBeNull();
  expect(findPrBodyMarker("<!-- losos-pr-issue-link: issue #3x -->")).toBeNull();
  expect(findPrBodyMarker("Closes #34")).toBeNull();
  expect(findPrBodyMarker("")).toBeNull();
});

test("created issue body names and links the pull request without copying its body", () => {
  const body = renderIssueBody(12, repo);
  expect(body).toContain("Tracks pull request #12.");
  expect(body).toContain("https://github.com/dasmatus/losos/pull/12");
  expect(body).toContain(issueBodyMarker(12));
  expect(body).not.toContain("Closes");
});

test("a bare template Closes # line is replaced in place", () => {
  expect(addClosingReference("Closes #", 5)).toBe("Closes #5");
  expect(addClosingReference("Closes #   ", 5)).toBe("Closes #5");
  expect(addClosingReference("Closes #\t", 5)).toBe("Closes #5");
  expect(addClosingReference("Closes # \nrest", 5)).toBe("Closes #5\nrest");
  expect(addClosingReference("Closes #   \nrest", 5)).toBe("Closes #5\nrest");
  expect(addClosingReference("Closes #\r\nrest", 5)).toBe("Closes #5\r\nrest");
  expect(addClosingReference("Closes #   \r\nrest", 5)).toBe("Closes #5\r\nrest");
});

test("replacement happens on the template's own line only, at line start", () => {
  expect(addClosingReference("Closes #", 5)).toBe("Closes #5");
  expect(addClosingReference("Closes #\n", 5)).toBe("Closes #5\n");
  expect(addClosingReference("intro\n\nCloses #\n\noutro", 5)).toBe("intro\n\nCloses #5\n\noutro");
  expect(addClosingReference("Closes #\nCloses #", 5)).toBe("Closes #5\nCloses #");
  expect(addClosingReference(" Closes #", 5)).toBe(" Closes #\n\nCloses #5");
  expect(addClosingReference("Closes # x", 5)).toBe("Closes # x\n\nCloses #5");
  expect(addClosingReference("closes #", 5)).toBe("closes #\n\nCloses #5");
});

test("otherwise a Closes line is appended, nothing else moves", () => {
  expect(addClosingReference("Hello", 5)).toBe("Hello\n\nCloses #5");
  expect(addClosingReference("Hello\n", 5)).toBe("Hello\n\n\nCloses #5");
  expect(addClosingReference("Hello   \n\nworld ", 5)).toBe("Hello   \n\nworld \n\nCloses #5");
  expect(addClosingReference("Hello\r\n", 5)).toBe("Hello\r\n\n\nCloses #5");
  expect(addClosingReference("Closes #1", 5)).toBe("Closes #1\n\nCloses #5");
  expect(addClosingReference("Closes #x", 5)).toBe("Closes #x\n\nCloses #5");
  expect(addClosingReference("x Closes #", 5)).toBe("x Closes #\n\nCloses #5");
});

test("a bare Closes # inside a code block is not rewritten in place", () => {
  expect(addClosingReference("```\nCloses #\n```", 5)).toBe("```\nCloses #\n```\n\nCloses #5");
  expect(addClosingReference("```\nCloses #\n```\nCloses #", 5)).toBe("```\nCloses #\n```\nCloses #5");
});

// ── workflow_run pull request discovery ───────────────────────────────────

test("prNumbersFromWorkflowRun reads open pull requests from a pull_request workflow run", () => {
  const workflowRun = {
    event: "pull_request",
    head_branch: "feature",
    head_repository: { full_name: repo },
    pull_requests: [
      { number: 12, state: "open" },
      { number: 34 },
      { number: 12, state: "open" },
      { number: 56, state: "closed" },
      { number: 0 },
      { number: -1 },
      { number: 1.5 },
      { number: "12" },
      { number: null },
      { title: "no number" },
      null,
      "nope",
    ],
  };
  expect(prNumbersFromWorkflowRun(workflowRun)).toEqual([12, 34]);
});

test("prNumbersFromWorkflowRun only considers runs whose event is pull_request", () => {
  const pullRequests = [{ number: 12 }];
  expect(isPullRequestWorkflowRun({ event: "pull_request", pull_requests: [] })).toBe(true);
  expect(isPullRequestWorkflowRun({ event: "push", pull_requests: pullRequests })).toBe(false);
  expect(isPullRequestWorkflowRun({ event: "schedule", pull_requests: pullRequests })).toBe(false);
  expect(isPullRequestWorkflowRun({ event: "merge_group", pull_requests: pullRequests })).toBe(false);
  expect(isPullRequestWorkflowRun({ event: "workflow_dispatch", pull_requests: pullRequests })).toBe(false);
  expect(isPullRequestWorkflowRun({ pull_requests: pullRequests })).toBe(false);
  expect(isPullRequestWorkflowRun(null)).toBe(false);
  expect(isPullRequestWorkflowRun("pull_request")).toBe(false);
  expect(prNumbersFromWorkflowRun({ event: "push", pull_requests: pullRequests })).toEqual([]);
  expect(prNumbersFromWorkflowRun({ event: "schedule", pull_requests: pullRequests })).toEqual([]);
  expect(prNumbersFromWorkflowRun({ event: "pull_request" })).toEqual([]);
  expect(prNumbersFromWorkflowRun({ event: "pull_request", pull_requests: null })).toEqual([]);
  expect(prNumbersFromWorkflowRun({ event: "pull_request", pull_requests: [] })).toEqual([]);
  expect(prNumbersFromWorkflowRun(null)).toEqual([]);
});

test("a fork pull_request run with empty pull_requests is looked up by head repository and branch", () => {
  const forkRun = {
    event: "pull_request",
    head_branch: "feature/fork-branch",
    head_repository: {
      full_name: "someone/losos",
      name: "losos",
      owner: { login: "someone" },
    },
    pull_requests: [],
  };
  expect(prNumbersFromWorkflowRun(forkRun)).toEqual([]);
  expect(headQueryFromWorkflowRun(forkRun)).toEqual({ owner: "someone", branch: "feature/fork-branch" });
});

test("head query owner comes from full_name when owner.login is missing", () => {
  const forkRun = {
    event: "pull_request",
    head_branch: "topic",
    head_repository: { full_name: "contributor/losos" },
    pull_requests: [],
  };
  expect(headQueryFromWorkflowRun(forkRun)).toEqual({ owner: "contributor", branch: "topic" });
});

test("head query for pull requests from this repository, too, when pull_requests is empty", () => {
  const run = {
    event: "pull_request",
    head_branch: "feature",
    head_repository: { full_name: repo, owner: { login: repo.split("/")[0] } },
    pull_requests: [],
  };
  expect(headQueryFromWorkflowRun(run)).toEqual({ owner: repo.split("/")[0], branch: "feature" });
});

test("head query is null when it cannot find a head repository and branch, or event is not pull_request", () => {
  expect(headQueryFromWorkflowRun({ event: "pull_request", head_branch: "x", pull_requests: [] })).toBeNull();
  expect(headQueryFromWorkflowRun({ event: "pull_request", head_repository: { full_name: "a/b" }, pull_requests: [] })).toBeNull();
  expect(headQueryFromWorkflowRun({ event: "pull_request", head_branch: "x", head_repository: {}, pull_requests: [] })).toBeNull();
  expect(headQueryFromWorkflowRun({ event: "push", head_branch: "x", head_repository: { full_name: "a/b" }, pull_requests: [] })).toBeNull();
  expect(headQueryFromWorkflowRun(null)).toBeNull();
});

test("prNumbersFromPullsList extracts open pull request numbers from a pulls listing", () => {
  expect(prNumbersFromPullsList(null)).toEqual([]);
  expect(prNumbersFromPullsList({})).toEqual([]);
  expect(
    prNumbersFromPullsList([
      { number: 3, state: "open", title: "x" },
      { number: 3, state: "open" },
      { number: 4, state: "closed" },
      { number: 5 },
      { number: "6" },
      { pull_request: true, number: 7 }, // pulls listing entries are pull requests anyway
      null,
    ]),
  ).toEqual([3, 5, 7]);
});

// ── can a pull_request run write? ─────────────────────────────────────────

test("pullRequestSkipReason skips forks and Dependabot, not pull requests from this repository", () => {
  const inside = { head: { repo: { full_name: repo } } };
  expect(pullRequestSkipReason(inside, repo, "someone")).toBeNull();
  expect(pullRequestSkipReason(inside, repo.toUpperCase(), "someone")).toBeNull();
  expect(pullRequestSkipReason(inside, repo, "dependabot[bot]")).toContain("Dependabot");
  expect(pullRequestSkipReason(inside, repo, "dependabot[bot]")).not.toBeNull();

  const fork = { head: { repo: { full_name: "someone/losos" } } };
  expect(pullRequestSkipReason(fork, repo, "someone")).not.toBeNull();
  expect(pullRequestSkipReason(fork, repo, "someone")).toContain("someone/losos");

  const forkDependabot = { head: { repo: { full_name: repo } } };
  expect(pullRequestSkipReason(forkDependabot, repo, "dependabot[bot]")).not.toBeNull();

  expect(pullRequestSkipReason({ head: { repo: null } }, repo, "x")).not.toBeNull();
  expect(pullRequestSkipReason({ head: null }, repo, "x")).not.toBeNull();
  expect(pullRequestSkipReason(null, repo, "x")).not.toBeNull();
  expect(pullRequestSkipReason({}, repo, "x")).not.toBeNull();
});

// ── the workflow file itself ──────────────────────────────────────────────

type JsonObject = Record<string, unknown>;

function obj(value: unknown): JsonObject {
  expect(typeof value === "object" && value !== null).toBe(true);
  return value as JsonObject;
}

function list(value: unknown): unknown[] {
  expect(Array.isArray(value)).toBe(true);
  return value as unknown[];
}

function loadWorkflow(name: string): JsonObject {
  const path = join(import.meta.dir, "..", "workflows", name);
  return obj(Bun.YAML.parse(readFileSync(path, "utf8")));
}

const workflow = loadWorkflow("pr-issue-link.yml");
const on = obj(workflow.on);
const jobs = obj(workflow.jobs);
const linkJob = obj(jobs.link);
const steps = list(linkJob.steps).map(obj);
const rawWorkflow = readFileSync(join(import.meta.dir, "..", "workflows", "pr-issue-link.yml"), "utf8");

test("pull_request replaces pull_request_target with the four event types", () => {
  expect(on.pull_request_target).toBeUndefined();
  expect(rawWorkflow.includes("pull_request_target")).toBe(true); // named in the header comment only
  const pullRequest = obj(on.pull_request);
  expect(pullRequest.types).toEqual(["opened", "edited", "reopened", "synchronize"]);
});

test("no trigger named pull_request_target", () => {
  expect(Object.keys(on)).not.toContain("pull_request_target");
});

test("workflow_run follows ci completed", () => {
  const workflowRun = obj(on.workflow_run);
  expect(workflowRun.workflows).toEqual(["ci"]);
  expect(workflowRun.types).toEqual(["completed"]);
});

test("workflow_dispatch keeps the pr number input", () => {
  const dispatch = obj(on.workflow_dispatch);
  const inputs = obj(dispatch.inputs);
  const pr = obj(inputs.pr);
  expect(pr.type).toBe("number");
  expect(pr.required).toBe(true);
});

test("schedule walks every open pull request periodically, off the hour marks", () => {
  const schedule = list(on.schedule);
  expect(schedule.length).toBe(1);
  const cron = String(obj(schedule[0] ?? {}).cron ?? "");
  expect(cron).toBe("23 */6 * * *");
  const minute = cron.split(" ")[0] ?? "";
  expect(minute).not.toBe("0");
  expect(minute).not.toBe("*");
});

test("permissions are exactly contents read, issues write, pull-requests write", () => {
  const expected = { contents: "read", issues: "write", "pull-requests": "write" };
  expect(obj(workflow.permissions)).toEqual(expected);
  expect(obj(linkJob.permissions)).toEqual(expected);
});

test("checkout uses the pull request base commit, or the default branch, never the head; no credentials persist", () => {
  const checkout = steps.find((step) => typeof step.uses === "string" && step.uses.startsWith("actions/checkout"));
  expect(checkout).toBeDefined();
  const withSteps = obj(checkout?.with ?? {});
  expect(withSteps["persist-credentials"]).toBe(false);
  const ref = String(withSteps.ref ?? "");
  expect(ref).toContain("github.event.pull_request.base.sha");
  expect(ref).toContain("github.event.repository.default_branch");
  expect(ref).not.toContain("pull_request.head");
  expect(ref).not.toContain("pull_request.merge");
  // No step checks out pull request code anywhere.
  for (const step of steps) {
    const stepWith = obj(step.with ?? {});
    expect(String(stepWith.ref ?? "")).not.toContain("pull_request.head");
  }
});

test("bun tests run on every trigger; forks and Dependabot only lose the write step", () => {
  const testStep = steps.find((step) => String(step.run ?? "").includes("bun test"));
  expect(testStep).toBeDefined();
  expect(testStep?.if).toBeUndefined();
  expect(testStep?.run).toContain("pr-issue-link.test.ts");

  const writeStep = steps.find((step) => String(step.run ?? "").includes("bun pr-issue-link.ts"));
  expect(writeStep).toBeDefined();
  const condition = String(writeStep?.if ?? "");
  expect(condition).toContain("github.event_name != 'pull_request'");
  expect(condition).toContain("github.event.pull_request.head.repo.full_name == github.repository");
  expect(condition).toContain("github.actor != 'dependabot[bot]'");

  const noticeStep = steps.find((step) => String(step.run ?? "").includes("::notice::"));
  expect(noticeStep).toBeDefined();
  const noticeCondition = String(noticeStep?.if ?? "");
  expect(noticeCondition).toContain("github.event_name == 'pull_request'");
  expect(noticeCondition).toContain("github.event.pull_request.head.repo.full_name != github.repository");
  expect(noticeCondition).toContain("github.actor == 'dependabot[bot]'");
  expect(String(noticeStep?.run ?? "").includes("workflow_run")).toBe(true);
});

test("PR_NUMBER picks the pull request, workflow_dispatch input, scheduled sweep, or workflow_run event", () => {
  const writeStep = steps.find((step) => String(step.run ?? "").includes("bun pr-issue-link.ts"));
  const envVars = obj(writeStep?.env ?? {});
  const prNumber = String(envVars.PR_NUMBER ?? "");
  expect(prNumber).toContain("github.event.pull_request.number");
  expect(prNumber).toContain("inputs.pr");
  expect(prNumber).toContain("github.event_name == 'schedule'");
  expect(prNumber).toContain("'all'");
  expect(envVars.GH_TOKEN).toContain("github.token");
  expect(envVars.REPO).toContain("github.repository");
});

test("concurrency serialises runs per pull request; nothing cancels an in-flight run", () => {
  const concurrency = obj(workflow.concurrency);
  const group = String(concurrency.group ?? "");
  expect(group).toContain("pr-issue-link-");
  expect(group).toContain("github.event.pull_request.number");
  expect(group).toContain("github.event.workflow_run.pull_requests[0].number");
  expect(group).toContain("inputs.pr");
  expect(concurrency["cancel-in-progress"]).toBe(false);
});

test("not wired into ci's required result check", () => {
  const ci = loadWorkflow("ci.yml");
  const ciJobs = obj(ci.jobs);
  const resultJob = obj(ciJobs.result);
  const needs = resultJob.needs;
  const needsList = Array.isArray(needs) ? needs : needs === undefined ? [] : [needs];
  expect(needsList).not.toContain("pr-issue-link");
  expect(needsList).not.toContain("link");
  expect(Object.keys(ciJobs)).not.toContain("pr-issue-link");
});
