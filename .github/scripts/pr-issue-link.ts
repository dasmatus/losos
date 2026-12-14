import { readFileSync } from "node:fs";

const CLOSING_KEYWORDS = [
  "close",
  "closes",
  "closed",
  "fix",
  "fixes",
  "fixed",
  "resolve",
  "resolves",
  "resolved",
] as const;

const KEYWORD_PATTERN = [...CLOSING_KEYWORDS].sort((a, b) => b.length - a.length).join("|");
const NUMBER_PATTERN = "[1-9][0-9]*";
const REPO_PATTERN = "[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+";
const SENTINEL = "\x00";

const PR_BODY_MARKER_RE = /<!-- losos-pr-issue-link: issue #([1-9][0-9]*) -->/;

const EMPTY_CLOSING_RE = /^Closes #[ \t]*(?=\r?\n|$)/gm;

type FenceState = {
  readonly marker: "`" | "~";
  readonly length: number;
};

declare global {
  interface ImportMeta {
    readonly main: boolean;
  }
}

export function issueBodyMarker(prNumber: number): string {
  return `<!-- losos-pr-issue-link: pr #${prNumber} -->`;
}

export function prBodyMarker(issueNumber: number): string {
  return `<!-- losos-pr-issue-link: issue #${issueNumber} -->`;
}

export function hasIssueBodyMarker(issueBody: string, prNumber: number): boolean {
  return issueBody.includes(issueBodyMarker(prNumber));
}

export function findPrBodyMarker(prBody: string): number | null {
  const match = prBody.match(PR_BODY_MARKER_RE);
  if (match === null) return null;
  const number = Number(match[1]);
  return Number.isInteger(number) && number > 0 ? number : null;
}

export function renderIssueBody(prNumber: number, repo: string): string {
  const url = `https://github.com/${repo}/pull/${prNumber}`;
  return `Tracks pull request #${prNumber}.\n\n${url}\n\n${issueBodyMarker(prNumber)}`;
}

function escapeRegExp(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function readFenceOpen(line: string): FenceState | null {
  const match = line.match(/^ {0,3}(`{3,}|~{3,})/);
  if (match === null) return null;
  const run = match[1] ?? "";
  if (run === "") return null;
  const marker = run[0];
  if (marker !== "`" && marker !== "~") return null;
  return { marker, length: run.length };
}

function isFenceClose(line: string, fence: FenceState): boolean {
  const re = new RegExp(`^ {0,3}${escapeRegExp(fence.marker)}{${fence.length},}\\s*$`);
  return re.test(line);
}

function stripFencedCodeBlocks(text: string): string {
  const lines = text.split("\n");
  const out: string[] = [];
  let fence: FenceState | null = null;
  for (const line of lines) {
    if (fence === null) {
      const opened = readFenceOpen(line);
      if (opened === null) {
        out.push(line);
      } else {
        fence = opened;
        out.push(SENTINEL);
      }
      continue;
    }
    if (isFenceClose(line, fence)) fence = null;
    out.push("");
  }
  return out.join("\n");
}

function stripInlineCode(text: string): string {
  let out = "";
  let i = 0;
  while (i < text.length) {
    if (text[i] !== "`") {
      out += text[i];
      i += 1;
      continue;
    }
    let runLength = 1;
    while (text[i + runLength] === "`") runLength += 1;
    const marker = "`".repeat(runLength);
    const close = findClosingBacktickRun(text, i + runLength, runLength);
    if (close === -1) {
      out += marker;
      i += runLength;
      continue;
    }
    out += SENTINEL;
    i = close + runLength;
  }
  return out;
}

function findClosingBacktickRun(text: string, from: number, runLength: number): number {
  let i = from;
  while (i < text.length) {
    if (text[i] !== "`") {
      i += 1;
      continue;
    }
    let run = 1;
    while (text[i + run] === "`") run += 1;
    if (run === runLength) return i;
    i += run;
  }
  return -1;
}

export function stripCodeSegments(text: string): string {
  return stripInlineCode(stripFencedCodeBlocks(text));
}

function closingReferenceRegex(): RegExp {
  return new RegExp(
    `(?<![A-Za-z0-9_])(?:${KEYWORD_PATTERN})(?![A-Za-z0-9_])` +
      `\\s*:?\\s*` +
      `(?:` +
      `#(?<shortNumber>${NUMBER_PATTERN})(?![A-Za-z0-9_])(?!\\.[0-9])` +
      `|(?<repoName>${REPO_PATTERN})#(?<repoNumber>${NUMBER_PATTERN})(?![A-Za-z0-9_])(?!\\.[0-9])` +
      `|https://github\\.com/(?<urlRepoName>${REPO_PATTERN})/issues/(?<urlNumber>${NUMBER_PATTERN})(?![A-Za-z0-9_])(?!\\.[0-9])` +
      `)`,
    "gi",
  );
}

function sameRepo(left: string | undefined, right: string): boolean {
  return (left ?? "").toLowerCase() === right.toLowerCase();
}

export function hasClosingReference(body: string, repo: string): boolean {
  const scan = stripCodeSegments(body);
  for (const match of scan.matchAll(closingReferenceRegex())) {
    const groups = match.groups ?? {};
    if (groups.shortNumber !== undefined) return true;
    if (groups.repoNumber !== undefined && sameRepo(groups.repoName, repo)) return true;
    if (groups.urlNumber !== undefined && sameRepo(groups.urlRepoName, repo)) return true;
  }
  return false;
}

function isInFencedCode(text: string, index: number): boolean {
  const before = text.slice(0, index);
  const lines = before.split(/\r\n|\n|\r/);
  let fence: FenceState | null = null;
  const completed = lines.length - 1;
  for (let i = 0; i < completed; i += 1) {
    const line = lines[i] ?? "";
    if (fence === null) {
      fence = readFenceOpen(line);
    } else if (isFenceClose(line, fence)) {
      fence = null;
    }
  }
  return fence !== null;
}

export function addClosingReference(body: string, issueNumber: number): string {
  const replacement = `Closes #${issueNumber}`;
  for (const match of body.matchAll(EMPTY_CLOSING_RE)) {
    const index = match.index;
    if (index === undefined) continue;
    if (isInFencedCode(body, index)) continue;
    return body.slice(0, index) + replacement + body.slice(index + match[0].length);
  }
  return `${body}\n\nCloses #${issueNumber}`;
}

// ── Finding pull requests from a workflow_run payload ─────────────────────

export type HeadQuery = {
  readonly owner: string;
  readonly branch: string;
};

function looseRecord(value: unknown): Record<string, unknown> | null {
  return typeof value === "object" && value !== null ? (value as Record<string, unknown>) : null;
}

function positiveInteger(value: unknown): number | null {
  return typeof value === "number" && Number.isInteger(value) && value > 0 ? value : null;
}

function pullRequestsField(workflowRun: unknown): unknown[] {
  const source = looseRecord(workflowRun);
  if (source === null || !Array.isArray(source.pull_requests)) return [];
  return source.pull_requests;
}

export function isPullRequestWorkflowRun(workflowRun: unknown): boolean {
  return looseRecord(workflowRun)?.event === "pull_request";
}

// Numbers of open pull requests listed in a `workflow_run` payload. GitHub
// leaves this list empty for pull requests from forks; `findPrsForWorkflowRun`
// then looks the pull request up by head repository and branch.
export function prNumbersFromWorkflowRun(workflowRun: unknown): number[] {
  if (!isPullRequestWorkflowRun(workflowRun)) return [];
  const numbers: number[] = [];
  for (const raw of pullRequestsField(workflowRun)) {
    const entry = looseRecord(raw);
    if (entry === null) continue;
    const number = positiveInteger(entry.number);
    if (number === null) continue;
    const state = stringField(entry, "state");
    if (state !== "" && state !== "open") continue;
    if (!numbers.includes(number)) numbers.push(number);
  }
  return numbers;
}

// What to query GET /repos/{repo}/pulls?head=<owner>:<branch>&state=open
// with when `workflow_run.pull_requests` lists nothing. `owner` is the head
// repository's owner, `branch` is `workflow_run.head_branch`.
export function headQueryFromWorkflowRun(workflowRun: unknown): HeadQuery | null {
  if (!isPullRequestWorkflowRun(workflowRun)) return null;
  const source = looseRecord(workflowRun);
  if (source === null) return null;
  const branch = stringField(source, "head_branch");
  if (branch === "") return null;
  const headRepo = looseRecord(source.head_repository);
  if (headRepo === null) return null;
  let owner = "";
  const headOwner = looseRecord(headRepo.owner);
  if (headOwner !== null) owner = stringField(headOwner, "login");
  if (owner === "") {
    const fullName = stringField(headRepo, "full_name");
    owner = fullName.split("/")[0] ?? "";
  }
  if (owner === "") return null;
  return { owner, branch };
}

export function prNumbersFromPullsList(entries: unknown): number[] {
  if (!Array.isArray(entries)) return [];
  const numbers: number[] = [];
  for (const raw of entries) {
    const entry = looseRecord(raw);
    if (entry === null) continue;
    const number = positiveInteger(entry.number);
    if (number === null) continue;
    const state = stringField(entry, "state");
    if (state !== "" && state !== "open") continue;
    if (!numbers.includes(number)) numbers.push(number);
  }
  return numbers;
}

async function findPrsForWorkflowRun(token: string, repo: string, workflowRun: unknown): Promise<number[]> {
  if (!isPullRequestWorkflowRun(workflowRun)) return [];
  const numbers = prNumbersFromWorkflowRun(workflowRun);
  if (numbers.length > 0) return numbers;
  const query = headQueryFromWorkflowRun(workflowRun);
  if (query === null) return [];
  const head = `${query.owner}:${query.branch}`;
  const path = `/repos/${repo}/pulls?head=${encodeURIComponent(head)}&state=open`;
  return prNumbersFromPullsList(await pages(token, path));
}

async function listOpenPullRequestNumbers(token: string, repo: string): Promise<number[]> {
  return prNumbersFromPullsList(await pages(token, `/repos/${repo}/pulls?state=open`));
}

// ── Can this pull_request run write? ───────────────────────────────────────

export function pullRequestSkipReason(prPayload: unknown, repo: string, actor: string): string | null {
  const pr = looseRecord(prPayload);
  const head = pr === null ? null : looseRecord(pr.head);
  const headRepo = head === null ? null : looseRecord(head.repo);
  const headFullName = headRepo === null ? "" : stringField(headRepo, "full_name");
  if (headFullName.toLowerCase() !== repo.toLowerCase()) {
    return `pull request head repository is ${headFullName === "" ? "unknown" : headFullName}, not ${repo}`;
  }
  if (actor === "dependabot[bot]") return "Dependabot pull requests get a read-only token";
  return null;
}

function readEventPayload(): unknown {
  const eventPath = process.env.GITHUB_EVENT_PATH ?? "";
  if (eventPath === "") return null;
  try {
    return JSON.parse(readFileSync(eventPath, "utf8")) as unknown;
  } catch {
    return null;
  }
}

type PullRequestInfo = {
  readonly number: number;
  readonly title: string;
  readonly body: string;
  readonly state: string;
  readonly merged: boolean;
  readonly draft: boolean;
};

function record(value: unknown): Record<string, unknown> {
  if (typeof value !== "object" || value === null) throw new Error("expected an object from GitHub");
  return value as Record<string, unknown>;
}

function stringField(source: Record<string, unknown>, key: string, fallback = ""): string {
  const value = source[key];
  return typeof value === "string" ? value : fallback;
}

function boolField(source: Record<string, unknown>, key: string): boolean {
  return source[key] === true;
}

function toPullRequest(json: unknown): PullRequestInfo {
  const source = record(json);
  const number = source.number;
  if (typeof number !== "number" || !Number.isInteger(number)) throw new Error("pull request has no number");
  return {
    number,
    title: stringField(source, "title"),
    body: typeof source.body === "string" ? source.body : "",
    state: stringField(source, "state"),
    merged: boolField(source, "merged"),
    draft: boolField(source, "draft"),
  };
}

function env(name: string): string {
  const value = process.env[name];
  if (value === undefined || value === "") throw new Error(`${name} is required`);
  return value;
}

function splitRepo(repo: string): { owner: string; name: string } {
  if (!/^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/.test(repo)) throw new Error(`REPO is not owner/name: ${repo}`);
  const [owner, name] = repo.split("/");
  if (owner === undefined || name === undefined || owner === "" || name === "") {
    throw new Error(`REPO is not owner/name: ${repo}`);
  }
  return { owner, name };
}

function githubHeaders(token: string, json = false): Record<string, string> {
  return {
    Accept: "application/vnd.github+json",
    Authorization: `Bearer ${token}`,
    "User-Agent": "losos-pr-issue-link",
    "X-GitHub-Api-Version": "2022-11-28",
    ...(json ? { "Content-Type": "application/json" } : {}),
  };
}

function apiMessage(json: unknown, text: string): string {
  if (typeof json === "object" && json !== null && "message" in json) {
    const message = (json as { message?: unknown }).message;
    if (typeof message === "string" && message !== "") return message;
  }
  return text === "" ? "no response body" : text.slice(0, 500);
}

async function request(
  token: string,
  path: string,
  method = "GET",
  body?: unknown,
): Promise<{ status: number; json: unknown; text: string }> {
  const response = await fetch(`https://api.github.com${path}`, {
    method,
    headers: githubHeaders(token, body !== undefined),
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const text = await response.text();
  let json: unknown = null;
  if (text !== "") {
    try {
      json = JSON.parse(text);
    } catch {
      json = text;
    }
  }
  return { status: response.status, json, text };
}

async function requestJson(token: string, path: string, method = "GET", body?: unknown): Promise<unknown> {
  const response = await request(token, path, method, body);
  if (response.status < 200 || response.status >= 300) {
    throw new Error(`GitHub ${response.status} ${method} ${path}: ${apiMessage(response.json, response.text)}`);
  }
  return response.json;
}

async function requestOk(token: string, path: string, method = "GET", body?: unknown): Promise<void> {
  const response = await request(token, path, method, body);
  if (response.status < 200 || response.status >= 300) {
    throw new Error(`GitHub ${response.status} ${method} ${path}: ${apiMessage(response.json, response.text)}`);
  }
}

function nextLink(header: string | null): string | null {
  if (header === null) return null;
  for (const part of header.split(",")) {
    const match = part.match(/<([^>]+)>;\s*rel="next"/);
    const url = match?.[1];
    if (url !== undefined) return url;
  }
  return null;
}

async function pages(token: string, path: string): Promise<unknown[]> {
  const out: unknown[] = [];
  let url: string | null = `https://api.github.com${path}${path.includes("?") ? "&" : "?"}per_page=100`;
  let count = 0;
  while (url !== null && count < 50) {
    count += 1;
    const response = await fetch(url, { headers: githubHeaders(token) });
    const text = await response.text();
    let json: unknown = null;
    if (text !== "") {
      try {
        json = JSON.parse(text);
      } catch {
        json = text;
      }
    }
    if (response.status < 200 || response.status >= 300 || !Array.isArray(json)) {
      throw new Error(`GitHub ${response.status} ${path}: ${apiMessage(json, text)}`);
    }
    out.push(...json);
    url = nextLink(response.headers.get("link"));
  }
  if (url !== null) console.log(`::warning::stopped after 50 pages of ${path}`);
  return out;
}

async function getPullRequest(token: string, repo: string, prNumber: number): Promise<PullRequestInfo> {
  return toPullRequest(await requestJson(token, `/repos/${repo}/pulls/${prNumber}`));
}

async function hasClosingIssuesReferences(token: string, repo: string, prNumber: number): Promise<boolean> {
  const { owner, name } = splitRepo(repo);
  const query = `query PullRequestClosingReferences($owner: String!, $name: String!, $number: Int!) {
    repository(owner: $owner, name: $name) {
      pullRequest(number: $number) {
        closingIssuesReferences(first: 1) { totalCount }
      }
    }
  }`;
  const response = await request(token, "/graphql", "POST", {
    query,
    variables: { owner, name, number: prNumber },
  });
  if (response.status < 200 || response.status >= 300) {
    throw new Error(`GitHub ${response.status} POST /graphql: ${apiMessage(response.json, response.text)}`);
  }
  const payload = record(response.json);
  if (Array.isArray(payload.errors) && payload.errors.length > 0) {
    throw new Error(`GitHub GraphQL: ${JSON.stringify(payload.errors).slice(0, 500)}`);
  }
  const data = payload.data;
  if (typeof data !== "object" || data === null) return false;
  const repository = (data as Record<string, unknown>).repository;
  if (typeof repository !== "object" || repository === null) return false;
  const pullRequest = (repository as Record<string, unknown>).pullRequest;
  if (typeof pullRequest !== "object" || pullRequest === null) return false;
  const references = (pullRequest as Record<string, unknown>).closingIssuesReferences;
  if (typeof references !== "object" || references === null) return false;
  const totalCount = (references as Record<string, unknown>).totalCount;
  if (typeof totalCount === "number" && totalCount > 0) return true;
  const nodes = (references as Record<string, unknown>).nodes;
  return Array.isArray(nodes) && nodes.length > 0;
}

async function findCreatedIssue(token: string, repo: string, prNumber: number, prBody: string): Promise<number | null> {
  const recorded = findPrBodyMarker(prBody);
  if (recorded !== null) return recorded;

  for (const raw of await pages(token, `/repos/${repo}/issues?state=all&sort=created&direction=desc`)) {
    if (typeof raw !== "object" || raw === null) continue;
    const entry = raw as Record<string, unknown>;
    if ("pull_request" in entry) continue;
    const number = entry.number;
    const body = typeof entry.body === "string" ? entry.body : "";
    if (typeof number !== "number" || !Number.isInteger(number)) continue;
    if (hasIssueBodyMarker(body, prNumber)) return number;
  }
  return null;
}

async function createIssue(token: string, repo: string, prNumber: number, title: string): Promise<number> {
  const created = record(
    await requestJson(token, `/repos/${repo}/issues`, "POST", {
      title,
      body: renderIssueBody(prNumber, repo),
    }),
  );
  const number = created.number;
  if (typeof number !== "number" || !Number.isInteger(number)) throw new Error("created issue has no number");
  return number;
}

async function updatePullRequestBody(token: string, repo: string, prNumber: number, body: string): Promise<void> {
  try {
    await requestOk(token, `/repos/${repo}/pulls/${prNumber}`, "PATCH", { body });
  } catch (error) {
    const detail = error instanceof Error ? error.message : String(error);
    throw new Error(`cannot edit pull request body for pull request #${prNumber}: ${detail}`);
  }
}

function escapeWorkflowData(text: string): string {
  return text.replace(/%/g, "%25").replace(/\r/g, "%0D").replace(/\n/g, "%0A");
}

function notice(message: string): void {
  console.log(`::notice::${escapeWorkflowData(message)}`);
}

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

// Link one open pull request. Does nothing when it already has a closing
// reference, when it was closed or merged, or when another run got there
// first. Re-checks for an already created, marked issue right before
// creating a new one.
async function processPullRequest(token: string, repo: string, prNumber: number): Promise<void> {
  const pr = await getPullRequest(token, repo, prNumber);
  if (pr.state !== "open" || pr.merged) {
    notice(`pull request #${prNumber} is closed or merged; nothing to do`);
    return;
  }

  if (hasClosingReference(pr.body, repo)) {
    console.log(`pull request #${prNumber} already has a closing reference to an issue; nothing to do`);
    return;
  }
  if (await hasClosingIssuesReferences(token, repo, prNumber)) {
    console.log(`pull request #${prNumber} already closes an issue; nothing to do`);
    return;
  }

  let issueNumber: number;
  const found = await findCreatedIssue(token, repo, prNumber, pr.body);
  if (found !== null) {
    issueNumber = found;
    console.log(`reusing issue #${issueNumber} for pull request #${prNumber}`);
  } else {
    // Re-check for an existing marked issue before creating: another run
    // may have created it since the check above.
    const recheck = await getPullRequest(token, repo, prNumber);
    if (recheck.state !== "open" || recheck.merged) {
      notice(`pull request #${prNumber} was closed or merged; leaving its body unchanged`);
      return;
    }
    if (hasClosingReference(recheck.body, repo)) {
      console.log(`pull request #${prNumber} already has a closing reference to an issue; leaving body unchanged`);
      return;
    }
    const foundAgain = await findCreatedIssue(token, repo, prNumber, recheck.body);
    if (foundAgain !== null) {
      issueNumber = foundAgain;
      console.log(`reusing issue #${issueNumber} for pull request #${prNumber}`);
    } else {
      issueNumber = await createIssue(token, repo, prNumber, pr.title);
      console.log(`created issue #${issueNumber} for pull request #${prNumber}`);
    }
  }

  const fresh = await getPullRequest(token, repo, prNumber);
  if (fresh.state !== "open" || fresh.merged) {
    notice(`pull request #${prNumber} was closed or merged; leaving its body unchanged`);
    return;
  }
  if (hasClosingReference(fresh.body, repo)) {
    console.log(`pull request #${prNumber} already has a closing reference to an issue; leaving body unchanged`);
    return;
  }

  const nextBody = addClosingReference(fresh.body, issueNumber);
  await updatePullRequestBody(token, repo, prNumber, nextBody);
  console.log(`added Closes #${issueNumber} to pull request #${prNumber}`);
}

type PrFailure = {
  readonly number: number;
  readonly message: string;
};

// Process every pull request; a failure on one pull request does not stop
// the rest. Failures are reported at the end and fail the run.
async function processMany(token: string, repo: string, numbers: number[]): Promise<void> {
  const failures: PrFailure[] = [];
  const seen = new Set<number>();
  for (const number of numbers) {
    if (seen.has(number)) continue;
    seen.add(number);
    try {
      await processPullRequest(token, repo, number);
    } catch (error) {
      const message = errorMessage(error);
      failures.push({ number, message });
      console.error(`pr-issue-link: pull request #${number} failed: ${message}`);
    }
  }

  if (failures.length === 0) return;
  console.error(`pr-issue-link: ${failures.length} pull request(s) failed:`);
  for (const failure of failures) console.error(`  pull request #${failure.number}: ${failure.message}`);
  for (const failure of failures) {
    console.log(`::error::pull request #${failure.number}: ${escapeWorkflowData(failure.message)}`);
  }
  const detail = failures.map((failure) => `pull request #${failure.number}: ${failure.message}`).join("\n");
  throw new Error(`${failures.length} pull request(s) failed\n${detail}`);
}

async function processAll(token: string, repo: string): Promise<void> {
  const numbers = await listOpenPullRequestNumbers(token, repo);
  console.log(`checking ${numbers.length} open pull request(s)`);
  await processMany(token, repo, numbers);
}

async function processWorkflowRun(token: string, repo: string): Promise<void> {
  const payload = looseRecord(readEventPayload());
  const workflowRun = payload === null ? null : (payload.workflow_run ?? null);
  if (!isPullRequestWorkflowRun(workflowRun)) {
    notice("workflow run was not triggered by a pull request; nothing to do");
    return;
  }
  const numbers = await findPrsForWorkflowRun(token, repo, workflowRun);
  if (numbers.length === 0) {
    notice("no open pull request found for this workflow run; nothing to do");
    return;
  }
  console.log(`checking ${numbers.length} pull request(s) for this workflow run`);
  await processMany(token, repo, numbers);
}

function parsePrNumber(raw: string): number {
  if (!/^[1-9][0-9]*$/.test(raw)) throw new Error("PR_NUMBER must be a positive integer or 'all'");
  const number = Number(raw);
  if (!Number.isInteger(number) || number < 1) throw new Error("PR_NUMBER must be a positive integer or 'all'");
  return number;
}

function pullRequestEventSkipReason(repo: string): string | null {
  const payload = looseRecord(readEventPayload());
  const prPayload = payload === null ? null : payload.pull_request;
  return pullRequestSkipReason(prPayload, repo, process.env.GITHUB_ACTOR ?? "");
}

async function main(): Promise<void> {
  const token = env("GH_TOKEN");
  const repo = process.env.REPO ?? process.env.GITHUB_REPOSITORY ?? "";
  if (repo === "") throw new Error("REPO is required");
  splitRepo(repo);

  const eventName = process.env.GITHUB_EVENT_NAME ?? "";
  const rawPrNumber = (process.env.PR_NUMBER ?? "").trim();

  if (rawPrNumber === "all") {
    await processAll(token, repo);
    return;
  }

  if (rawPrNumber !== "") {
    if (eventName === "pull_request") {
      const skip = pullRequestEventSkipReason(repo);
      if (skip !== null) {
        notice(`${skip}; the pull_request token cannot write; the workflow_run pass will link it.`);
        return;
      }
    }
    await processPullRequest(token, repo, parsePrNumber(rawPrNumber));
    return;
  }

  if (eventName === "workflow_run") {
    await processWorkflowRun(token, repo);
    return;
  }
  if (eventName === "schedule") {
    await processAll(token, repo);
    return;
  }
  if (eventName === "pull_request") {
    const skip = pullRequestEventSkipReason(repo);
    if (skip !== null) {
      notice(`${skip}; the pull_request token cannot write; the workflow_run pass will link it.`);
      return;
    }
  }
  throw new Error("PR_NUMBER is required: a positive integer, 'all', or a workflow_run event");
}

if (import.meta.main) {
  void main().catch((error: unknown) => {
    console.error(`pr-issue-link: ${error instanceof Error ? error.message : String(error)}`);
    process.exit(1);
  });
}
